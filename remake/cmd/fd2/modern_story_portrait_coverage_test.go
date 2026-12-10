package main

import (
	"encoding/json"
	"os"
	"path/filepath"
	"testing"
)

// #320、#343：正式章節對白用到的每個說話者（含戰場單位自己的戰鬥圖），在真實 HD 包裡都要有 80 與 480 兩份頭像；
// 缺一號，HD 美術下那句對白就回「modern portrait for speaker N is unavailable」。
// 說話者清單取自 tools/fd2_dialogue_speaker_inventory.py 的盤點。
// 需要真實 HD 包：FD2_HD_PORTRAIT_COVERAGE=1 並以 FD2_MODERN_THEME_PACK 指向它。
func TestModernStoryPortraitsCoverDialogueSpeakerInventory(t *testing.T) {
	if os.Getenv("FD2_HD_PORTRAIT_COVERAGE") != "1" {
		t.Skip("需要真實 HD 包")
	}
	pack := os.Getenv("FD2_MODERN_THEME_PACK")
	if pack == "" {
		t.Fatal("FD2_MODERN_THEME_PACK required")
	}
	raw, err := os.ReadFile(filepath.Join("..", "..", "..", "docs", "data", "fd2-dialogue-speaker-inventory-20261211.json"))
	if err != nil {
		t.Fatal(err)
	}
	var inventory struct {
		Speakers []struct {
			Speaker int `json:"speaker"`
		} `json:"speakers"`
	}
	if err := json.Unmarshal(raw, &inventory); err != nil {
		t.Fatal(err)
	}
	if len(inventory.Speakers) == 0 {
		t.Fatal("empty speaker inventory")
	}
	set, err := loadModernStoryPortraitSet(assetPath("assets/themes/modern/catalog.json"), pack)
	if err != nil {
		t.Fatal(err)
	}
	var missing []int
	for _, s := range inventory.Speakers {
		p := set.portraits[s.Speaker]
		if p == nil || p.image == nil || p.hdImage == nil {
			missing = append(missing, s.Speaker)
		}
	}
	if len(missing) != 0 {
		t.Fatalf("缺 HD 頭像的說話者：%v", missing)
	}
	t.Logf("%d 個說話者都有 HD 頭像", len(inventory.Speakers))
}
