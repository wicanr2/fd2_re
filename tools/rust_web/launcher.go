//go:build ignore

// 本機測試用靜態伺服器。以 go build launcher.go 直接建置，不連結遊戲引擎。
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"flag"
	"fmt"
	"io"
	"log"
	"net"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"time"
)

func main() {
	log.SetFlags(0)
	exe, err := os.Executable()
	if err != nil {
		log.Fatal(err)
	}
	root := filepath.Dir(exe)
	hd := flag.String("hd", filepath.Join(root, "hd.pak"), "本機 HD 素材包")
	port := flag.Int("port", 19895, "本機連接埠，變更後瀏覽器存檔會分開")
	manual := flag.Bool("no-browser", false, "不自動開啟瀏覽器")
	flag.Parse()
	if *port < 1 || *port > 65535 {
		log.Fatal("連接埠必須在 1 到 65535 之間")
	}
	data, err := os.ReadFile(filepath.Join(root, "files.json"))
	if err != nil {
		log.Fatal(err)
	}
	var hashes map[string]string
	if err := json.Unmarshal(data, &hashes); err != nil {
		log.Fatal(err)
	}
	files := map[string]*os.File{}
	var verifiedHD os.FileInfo
	log.Println("正在核對本機 HD 包與遊戲檔案…")
	for _, name := range []string{"hd.pak", "assets.pak", "index.html", "fd2.js", "fd2_bg.wasm"} {
		path := filepath.Join(root, name)
		if name == "hd.pak" {
			path = *hd
		}
		f, err := os.Open(path)
		if err != nil {
			log.Fatal(err)
		}
		defer f.Close()
		info, err := f.Stat()
		if err != nil || !info.Mode().IsRegular() || info.Size() == 0 {
			log.Fatal("檔案不可讀或為空 ", path)
		}
		h := sha256.New()
		if _, err := io.Copy(h, f); err != nil || hex.EncodeToString(h.Sum(nil)) != hashes[name] {
			log.Fatal("檔案與本機完整包不符 ", path)
		}
		files["/"+name] = f
		if name == "hd.pak" {
			verifiedHD = info
		}
	}
	addr := fmt.Sprintf("127.0.0.1:%d", *port)
	ln, err := net.Listen("tcp4", addr)
	if err != nil {
		log.Fatal("無法使用本機連接埠，請確認是否已啟動 ", err)
	}
	defer ln.Close()
	handler := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Host != addr || r.Header.Get("Sec-Fetch-Site") == "cross-site" || (r.Method != "GET" && r.Method != "HEAD") {
			http.Error(w, "拒絕存取", http.StatusForbidden)
			return
		}
		path := r.URL.Path
		if path == "/" {
			path = "/index.html"
		}
		f := files[path]
		if f == nil {
			http.NotFound(w, r)
			return
		}
		info, err := f.Stat()
		if err != nil {
			http.Error(w, "讀取失敗", http.StatusInternalServerError)
			return
		}
		if path == "/hd.pak" {
			if info.Size() != verifiedHD.Size() || !info.ModTime().Equal(verifiedHD.ModTime()) {
				http.Error(w, "HD 包已變更，請重啟", http.StatusConflict)
				return
			}
			w.Header().Set("X-FD2-Verified", hashes["hd.pak"])
		}
		w.Header().Set("Cache-Control", "no-store")
		w.Header().Set("Cross-Origin-Resource-Policy", "same-origin")
		w.Header().Set("X-Frame-Options", "DENY")
		w.Header().Set("X-Content-Type-Options", "nosniff")
		w.Header().Set("Content-Type", map[string]string{
			".js": "text/javascript", ".html": "text/html; charset=utf-8", ".wasm": "application/wasm",
			".pak": "application/octet-stream",
		}[filepath.Ext(path)])
		http.ServeContent(w, r, path, info.ModTime(), io.NewSectionReader(f, 0, info.Size()))
	})
	url := "http://" + addr + "/?local=1"
	log.Println("瀏覽器開啟", url)
	log.Println("遊玩時保持此視窗開啟。按 Ctrl+C 結束。")
	if !*manual {
		cmd := exec.Command("xdg-open", url)
		switch runtime.GOOS {
		case "windows":
			cmd = exec.Command("rundll32.exe", "url.dll,FileProtocolHandler", url)
		case "darwin":
			cmd = exec.Command("open", url)
		}
		go func() {
			if err := cmd.Run(); err != nil {
				log.Println("請手動開啟上列網址。")
			}
		}()
	}
	server := http.Server{Handler: handler, ReadHeaderTimeout: 5 * time.Second, IdleTimeout: 90 * time.Second}
	log.Fatal(server.Serve(ln))
}
