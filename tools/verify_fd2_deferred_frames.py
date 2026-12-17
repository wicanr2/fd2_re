"""在 Docker 比對第 24 章 r3 的原始失敗目錄與新重跑目錄（#206）。"""
import argparse
import hashlib
import json
from pathlib import Path


def require(ok, label):
    if not ok:
        raise ValueError(label)


def read(path):
    return json.loads(path.read_bytes())


def verify(old, new):
    reference = read(old / "runner.json")
    current = read(new / "runner.json")
    for field in ("original_fd2_exe_sha256", "control_plan", "heap_profile", "force_enemy_clear_declared"):
        require(reference[field] == current[field], field)
    require(current["control_plan"].endswith("/ch24-sample-r3.jsonl"), "必須使用會連續延後截圖的 r3")
    require(current["original_fd2_exe_sha256"] == "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f",
            "原版版本不同")
    require(current["dosgolem_tracked_dirty_files"] == current["dosgolem_untracked_files"] == 0, "來源未凍結")
    evidence = read(Path(__file__).resolve().parents[1] / "docs/data/fd2-remake-toolchain-recovery-20261015.json")
    expected = evidence["deferred_frame_followup_20261215"]
    for name in ("actions", "control-history", "eip-trace"):
        filename = f"{name}.jsonl"
        data = (old / filename).read_bytes()
        require(hashlib.sha256(data).hexdigest() == expected[name.replace("-", "_") + "_sha256"], filename)
        require(data == (new / filename).read_bytes(), filename)
    names = [f"checkpoint-{n:04d}" for n in range(209)]
    for path in old, new:
        require(sorted(p.stem for p in path.glob("checkpoint-*.json")) == names, path)
    deferred = {}
    for label in names:
        source = read(old / f"{label}.json")
        state = read(new / f"{label}.json")
        # 2026-10-15 的執行器尚無選擇性鎖血。只容許多出未啟用的政策紀錄。
        if "hp_lock_control" not in source and "hp_lock_control" in state:
            lock = state.pop("hp_lock_control")
            require(not any(lock[k] for k in ("active", "enabled", "updates", "writes_by_index")), label)
        require(state == source, f"{label} 狀態分歧")
        png = f"{label}.png"
        if label == "checkpoint-0162":
            require(not (old / png).exists(), "舊收據沒有重現缺圖")
        else:
            require((old / png).read_bytes() == (new / png).read_bytes(), png)
        timing = new / f"deferred-{label}.json"
        require(timing.exists() == state["frame_deferred"], timing)
        if state["frame_deferred"]:
            receipt = read(timing)
            require(receipt["label"] == label and receipt["source_step"] == state["steps"]
                    and receipt["source_eip"] == state["eip"], timing)
            require(receipt["delay_steps"] == receipt["capture_step"] - state["steps"] > 0, timing)
            deferred[label] = receipt
    a, b = (deferred[f"checkpoint-{n:04d}"] for n in (162, 163))
    require(b["source_step"] == a["source_step"] + 1, "兩筆來源必須相隔一步")
    require(a["capture_step"] == b["capture_step"] and a["capture_eip"] == b["capture_eip"], "輸出邊界不同")
    require(a["capture_step"] == expected["capture_step"] and a["capture_eip"] == expected["capture_eip"],
            "與已核對的完成邊界不同")
    require((new / "checkpoint-0162.png").read_bytes() == (new / "checkpoint-0163.png").read_bytes(),
            "同一完成邊界的畫面不同")
    return {"checkpoints": len(names), "deferred": len(deferred), "pair": [a, b]}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("old", type=Path)
    parser.add_argument("new", type=Path)
    args = parser.parse_args()
    print(json.dumps(verify(args.old, args.new), ensure_ascii=False))
