package main

import (
	"bytes"
	"testing"

	"github.com/wicanr2/fd2_re/remake/internal/indexedmap"
)

// #342：0x12CEA 開頭的 0x11CAC(0) 是一般地圖重繪，敵方聚焦把鏡頭移走後，原生地圖緩衝與發布的
// 穩定來源都是新鏡頭的合成。敵方指令、道具與攻擊演出在同一次 Update 裡就拿這份緩衝當底圖；
// 聚焦不補合成時來源停在聚焦前的鏡頭。
func TestAIFocusRecomposesNativeMapAtNewCamera(t *testing.T) {
	g, _, _ := nativeCommand32PresentationFixture(t)
	before := g.st.NativeMapViewState
	g.aiFocusCursor(g.st.W-1, g.st.H-1)
	after := g.st.NativeMapViewState
	if before.CameraX == after.CameraX && before.CameraY == after.CameraY {
		t.Fatalf("鏡頭要移動：%+v", after)
	}
	if g.loadErr != "" {
		t.Fatal(g.loadErr)
	}
	src := g.nativeMapFrameSource
	if src == nil || src.Frame.CameraX != after.CameraX || src.Frame.CameraY != after.CameraY {
		t.Fatalf("穩定來源停在聚焦前的鏡頭：%+v → %+v", before, after)
	}
	work := append([]byte(nil), g.nativeMapWork...)
	vga := append([]byte(nil), g.nativeMapVGA...)
	if err := indexedmap.ComposeNativeFrame(work, vga, *src); err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(vga, g.nativeMapVGA) {
		t.Fatal("原生畫格不是聚焦後的合成")
	}
}
