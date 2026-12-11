import json
import hashlib
from copy import deepcopy
import sys
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import verify_chapter_parity as vp  # noqa: E402


class BoundedSaveAcceptance(unittest.TestCase):
    def setUp(self):
        self.policy_id = "ch25-opaque-20261016"
        self.policy = json.loads(vp.SAVE_POLICIES[self.policy_id].read_text())["save_acceptance_policy"]
        self.entry = {"status": "fail", "byte_report": deepcopy(self.policy["byte_report"]),
                      "oracle_save_sha256": self.policy["oracle_save_sha256"],
                      "remake_save_sha256": self.policy["remake_save_sha256"]}
        self.context = {
            "chapter": 25, "frame_policy": "advisory",
            "manifest": {"output_sha256": self.policy["input_save_sha256"]},
            "plan_sha256": self.policy["plan_sha256"],
            "runner": {"original_fd2_exe_sha256": self.policy["exe_sha256"],
                       "dosgolem_commit": self.policy["dosgolem_commit"]},
        }

    def test_explicit_policy_preserves_every_difference_and_reports_inequality(self):
        before = deepcopy(self.entry["byte_report"])
        vp.apply_save_policy(self.entry, self.policy_id, **self.context)
        self.assertEqual(self.entry["status"], "accepted_disclosed_difference")
        self.assertFalse(self.entry["bytes_equal"])
        self.assertTrue(self.entry["all_other_plaintext_equal"])
        self.assertEqual(self.entry["byte_report"], before)
        self.assertEqual(len(before["differences"]), 9)

    def test_default_strict_does_not_apply_the_exception(self):
        before = deepcopy(self.entry)
        vp.apply_save_policy(self.entry, "strict", **self.context)
        self.assertEqual(self.entry, before)
        with self.assertRaisesRegex(ValueError, "unknown save policy"):
            vp.apply_save_policy(self.entry, "ignore-opaque", **self.context)

    def test_other_chapter_profile_input_plan_and_runner_cannot_use_policy(self):
        for field in ("chapter", "frame_policy", "manifest", "plan_sha256", "runner_exe", "runner_commit"):
            with self.subTest(field=field):
                context = deepcopy(self.context)
                if field == "chapter":
                    context[field] = 26
                elif field == "frame_policy":
                    context[field] = "strict"
                elif field == "manifest":
                    context[field]["output_sha256"] = "0" * 64
                elif field == "plan_sha256":
                    context[field] = "0" * 64
                elif field == "runner_exe":
                    context["runner"]["original_fd2_exe_sha256"] = "0" * 64
                else:
                    context["runner"]["dosgolem_commit"] = "0" * 40
                entry = deepcopy(self.entry)
                vp.apply_save_policy(entry, self.policy_id, **context)
                self.assertEqual(entry["status"], "fail")
                self.assertTrue(entry["acceptance_policy"]["mismatches"])

    def test_any_new_missing_or_changed_difference_and_wrong_hash_are_rejected(self):
        for mutation in ("extra", "missing", "value", "offset", "count", "size", "no_report",
                         "oracle_save_sha256", "remake_save_sha256"):
            with self.subTest(mutation=mutation):
                entry = deepcopy(self.entry)
                report = entry["byte_report"]
                if mutation == "extra":
                    report["differences"].append({"plain_offset": "0x392c", "oracle": 3, "remake": 0})
                    report["difference_count"] += 1
                elif mutation == "missing":
                    report["differences"].pop()
                    report["difference_count"] -= 1
                elif mutation == "value":
                    report["differences"][0]["remake"] = 1
                elif mutation == "offset":
                    report["differences"][0]["record_offset"] = "0x31"
                elif mutation == "count":
                    report["difference_count"] = 7
                elif mutation == "size":
                    report["size"] += 1
                elif mutation == "no_report":
                    del entry["byte_report"]
                else:
                    entry[mutation] = "0" * 64
                vp.apply_save_policy(entry, self.policy_id, **self.context)
                self.assertEqual(entry["status"], "fail")

    def test_policy_cannot_override_missing_original_writer_or_planned_save(self):
        for status in ("original_save_write_missing", "planned_save_missing", "blocked", "not_sampled", "ok"):
            with self.subTest(status=status):
                entry = {**deepcopy(self.entry), "status": status}
                vp.apply_save_policy(entry, self.policy_id, **self.context)
                self.assertEqual(entry["status"], "save_policy_not_applicable" if status in ("ok", "not_sampled") else status)
                self.assertEqual(entry["acceptance_policy"]["status"], "not_applicable")


class StartSaveAcceptance(BoundedSaveAcceptance):
    def setUp(self):
        super().setUp()
        self.policy_id = "ch01-start-residual-20261017"
        self.policy = json.loads(vp.SAVE_POLICIES[self.policy_id].read_text())["save_acceptance_policy"]
        self.entry = {"status": "fail", "byte_report": deepcopy(self.policy["byte_report"]),
                      "oracle_save_sha256": self.policy["oracle_save_sha256"],
                      "remake_save_sha256": self.policy["remake_save_sha256"]}
        self.context.update(chapter=1,
            manifest={"output_sha256": self.policy["input_save_sha256"]},
            plan_sha256=self.policy["plan_sha256"],
            runner={"original_fd2_exe_sha256": self.policy["exe_sha256"],
                    "dosgolem_commit": self.policy["dosgolem_commit"]})

    def test_explicit_policy_preserves_every_difference_and_reports_inequality(self):
        before = deepcopy(self.entry["byte_report"])
        vp.apply_save_policy(self.entry, self.policy_id, **self.context)
        self.assertEqual(self.entry["status"], "accepted_disclosed_difference")
        self.assertFalse(self.entry["bytes_equal"])
        self.assertEqual(self.entry["byte_report"], before)
        self.assertEqual(len(before["differences"]), 2228)


class CeliaSaveAcceptance(BoundedSaveAcceptance):
    def setUp(self):
        super().setUp()
        self.policy_id = "ch02-celia-residual-20261017"
        self.policy = json.loads(vp.SAVE_POLICIES[self.policy_id].read_text())["save_acceptance_policy"]
        self.entry = {"status": "fail", "byte_report": deepcopy(self.policy["byte_report"]),
                      "oracle_save_sha256": self.policy["oracle_save_sha256"],
                      "remake_save_sha256": self.policy["remake_save_sha256"]}
        self.context.update(chapter=2,
            manifest={"output_sha256": self.policy["input_save_sha256"]},
            plan_sha256=self.policy["plan_sha256"],
            runner={"original_fd2_exe_sha256": self.policy["exe_sha256"],
                    "dosgolem_commit": self.policy["dosgolem_commit"]})

    def test_explicit_policy_preserves_every_difference_and_reports_inequality(self):
        before = deepcopy(self.entry["byte_report"])
        vp.apply_save_policy(self.entry, self.policy_id, **self.context)
        self.assertEqual(self.entry["status"], "accepted_disclosed_difference")
        self.assertFalse(self.entry["bytes_equal"])
        self.assertTrue(self.entry["all_other_plaintext_equal"])
        self.assertEqual(self.entry["byte_report"], before)
        self.assertEqual(len(before["differences"]), 11)


class SaveByteReport(unittest.TestCase):
    def test_all_plain_bytes_and_checksum_are_reported_without_waiver(self):
        with tempfile.TemporaryDirectory() as directory:
            original, remake = Path(directory) / "original.SAV", Path(directory) / "remake.SAV"
            plain = bytearray(vp.fd2save.FILE_SIZE)
            original.write_bytes(vp.fd2save.encode(plain))
            offset = vp.fd2save.SLOT_OFFSET + 25 * vp.fd2save.UNIT_SIZE + 0x28
            plain[offset] = 98
            remake.write_bytes(vp.fd2save.encode(plain))
            hashes = {"oracle_save_sha256": hashlib.sha256(original.read_bytes()).hexdigest(),
                      "remake_save_sha256": hashlib.sha256(remake.read_bytes()).hexdigest(), "status": "fail"}
            report = vp.save_byte_report(original, remake, hashes)
            self.assertEqual(report["status"], "different")
            self.assertEqual(hashes["status"], "fail")
            self.assertEqual(report["differences"][0], {
                "plain_offset": f"0x{offset:04x}", "oracle": 0, "remake": 98,
                "slot": 0, "region": "roster", "record_index": 25, "record_offset": "0x28"})
            self.assertEqual(report["differences"][1]["region"], "checksum")
            remake.write_bytes(original.read_bytes())
            hashes["remake_save_sha256"] = hashes["oracle_save_sha256"]
            self.assertEqual(vp.save_byte_report(original, remake, hashes)["differences"], [])

    def test_wrong_provenance_and_invalid_checksum_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "FD2.SAV"
            path.write_bytes(vp.fd2save.encode(bytes(vp.fd2save.FILE_SIZE)))
            correct = hashlib.sha256(path.read_bytes()).hexdigest()
            with self.assertRaisesRegex(ValueError, "recorded save"):
                vp.save_byte_report(path, path, {"oracle_save_sha256": "0" * 64})
            invalid = bytearray(path.read_bytes())
            invalid[-1] ^= 1
            path.write_bytes(invalid)
            digest = hashlib.sha256(invalid).hexdigest()
            with self.assertRaisesRegex(ValueError, "checksum mismatch"):
                vp.save_byte_report(path, path, {"oracle_save_sha256": digest, "remake_save_sha256": correct})


class RequiredSelfRestoreItem(unittest.TestCase):
    def test_missing_item_use_cannot_satisfy_plan(self):
        plan = [{"move_unit": {"from_index": 16, "use_item_slot": 2, "use_item_id": 195}}]
        absent = vp.plan_completion(plan, [], [])
        self.assertFalse(absent["ok"])
        action = {"kind": "item_use", "seq": 10}
        checkpoint = {"kind": "item_use", "oracle_seq": 10}
        present = vp.plan_completion(plan, [action], [checkpoint])
        self.assertTrue(present["ok"], present)


class FramePolicyIntegration(unittest.TestCase):
    def test_advisory_does_not_hide_flow_or_save_failures(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            oracle, remake = root / "oracle", root / "remake"
            oracle.mkdir()
            remake.mkdir()
            manifest, plan, output = root / "manifest.json", root / "plan.jsonl", root / "result.json"
            manifest.write_text(json.dumps({"output_sha256": "a" * 64}))
            plan.write_text(json.dumps({"mark": "round_2"}) + "\n")
            (oracle / "runner.json").write_text(json.dumps({"dosgolem_commit": "a" * 40}))
            action = {"kind": "mark", "label": "round_2", "seq": 1}
            (oracle / "actions.jsonl").write_text(json.dumps(action) + "\n")
            unit = {"camp": 2, "x": 1, "y": 2, "hp": 10}
            original = {"view": {"round": 2, "gold": 0}, "units": [unit],
                        "input_chain": ["0x117F8"], "eip": "0x4DEF7"}
            (oracle / "checkpoint-0001.json").write_text(json.dumps(original))
            cp = {"kind": "mark:round_2", "oracle_seq": 1, "ui": "cursor", "round": 2,
                  "gold": 0, "units": [unit], "frame": "missing-p0.png"}

            def run(point, policy=None):
                (remake / "checkpoints.jsonl").write_text(json.dumps(point) + "\n")
                args = ["verify", "--chapter", "24", "--oracle", str(oracle), "--remake", str(remake),
                        "--slot-manifest", str(manifest), "--plan", str(plan), "--out", str(output)]
                if policy:
                    args += ["--frame-policy", policy]
                with patch.object(sys, "argv", args):
                    status = vp.main()
                return status, json.loads(output.read_text())

            status, receipt = run(cp)
            self.assertEqual(status, 1)
            self.assertTrue(receipt["gates"]["frames"]["required"])
            status, receipt = run(cp, "advisory")
            self.assertEqual(status, 0)
            self.assertEqual(receipt["verification_profile"], "flow")
            self.assertFalse(receipt["gates"]["frames"]["ok"])
            self.assertFalse(receipt["gates"]["frames"]["required"])
            self.assertEqual(receipt["gates"]["frames"]["points"][0]["status"], "frame_missing_or_no_pillow")
            for changed in ({**cp, "units": [{**unit, "hp": 9}]}, {**cp, "ui": "town"},
                            {**cp, "gold": 1}, {**cp, "kind": "runtime_error", "note": "failed"}):
                with self.subTest(changed=changed):
                    status, receipt = run(changed, "advisory")
                    self.assertEqual(status, 1)
            plan.write_text(json.dumps({"mark": "round_3"}) + "\n")
            self.assertEqual(run(cp, "advisory")[0], 1)


class PairingAndUnits(unittest.TestCase):
    def test_map_admission_excludes_positive_hp_record_rejected_by_raw_bit0(self):
        # 正常START seq191的record9：32917→32975寫bit0，HP仍28。
        rows = [
            {"camp": 0, "x": 4, "y": 23, "hp": 28, "byte5": 1},
            {"camp": 2, "x": 7, "y": 14, "hp": 42, "byte5": 0x80},
            {"camp": 0, "x": 3, "y": 18, "hp": 0, "byte5": 0},
        ]
        self.assertEqual(vp.oracle_units({"units": rows}), {(2, 7, 14)})
        self.assertEqual(vp.oracle_hp({"units": rows}), {(2, 7, 14): 42})
        self.assertEqual(vp.oracle_units({"units": [{"camp": 0, "x": 1, "y": 2, "hp": 3}]}), {(0, 1, 2)})

    def test_same_seq_wait_and_mark_use_unique_source_action(self):
        owner = {"input_chain": ["0x117F8"]}
        wait = {"kind": "wait", "seq": 1277}
        mark = {"kind": "mark", "label": "step_round7", "seq": 1277}
        for actions in ([wait, mark], [mark, wait]):
            for kind in ("wait", "mark:step_round7"):
                with self.subTest(order=actions, kind=kind):
                    cp = {"kind": kind, "ui": "cursor"}
                    point = vp.compare_node(actions, cp, owner, 1277)
                    self.assertEqual(point["status"], "ok")
                    self.assertEqual(point["oracle_action_candidates"], 2)
                    self.assertEqual(point["oracle_matching_actions"], 1)
                    self.assertEqual(point["oracle_action_kind"], "mark" if kind.startswith("mark:") else "wait")
                    if kind.startswith("mark:"):
                        self.assertEqual(point["oracle_action_label"], "step_round7")
                    wrong_ui = vp.compare_node(actions, {**cp, "ui": "town"}, owner, 1277)
                    self.assertEqual(wrong_ui["status"], "node_differ")
        cp = {"kind": "mark:step_round7", "ui": "cursor"}
        forged = vp.compare_node([{"kind": "mark:step_round7", "seq": 1277}], cp, owner, 1277)
        self.assertEqual(forged["status"], "node_differ")
        for actions in ([wait, {**mark, "label": "step_round8"}],
                        [wait, {**mark, "kind": "wait"}]):
            point = vp.compare_node(actions, cp, owner, 1277)
            self.assertEqual(point["status"], "missing_matching_oracle_action")
            self.assertFalse(vp.node_gate_ok([point], {"ok": True}, [cp]))
        for actions in ([wait, mark, dict(mark)], [wait, dict(wait), mark]):
            kind = "mark:step_round7" if actions[1]["kind"] == "mark" else "wait"
            point = vp.compare_node(actions, {"kind": kind, "ui": "cursor"}, owner, 1277)
            self.assertEqual(point["status"], "ambiguous_oracle_action")
            self.assertFalse(vp.node_gate_ok([point], {"ok": True}, []))

    def test_active_dialogue_wait_pc_requires_fingerprint_and_caller(self):
        # 原版第七章sample-r6 seq1894；EIP與返回鏈分別核對。
        cp = {"exe_sha256": "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f",
              "eip": "0x16D0A", "input_chain": ["0x1ACEE", "0x1B71C", "0x18FEF"]}
        action = {"kind": "attack_result", "seq": 1894}
        remake = {"kind": "attack_result", "ui": "dialogue"}
        point = vp.compare_node([action], remake, cp, 1894)
        self.assertEqual(point["status"], "ok")
        self.assertEqual(point["oracle_ui"], "dialogue")
        # #195：第17章seq677在同一wait owner的tick讀取前指令。
        early_cp = {**cp, "eip": "0x16D05"}
        early_point = vp.compare_node([action], remake, early_cp, 1894)
        self.assertEqual(early_point["status"], "ok")
        self.assertEqual(early_point["oracle_ui"], "dialogue")
        # #345：等tick區段0x16D00..0x16D18的8個指令邊界（第16章seq1039在16D00）。
        call_cp = {**cp, "eip": "0x16D00"}
        for eip in ("0x16D00", "0x16D0D", "0x16D0E", "0x16D13", "0x16D15", "0x16D18"):
            point = vp.compare_node([action], remake, {**cp, "eip": eip}, 1894)
            self.assertEqual(point["status"], "ok", eip)
            self.assertEqual(point["oracle_ui"], "dialogue", eip)
        for bad in ({**early_cp, "exe_sha256": "wrong"},
                    {**early_cp, "input_chain": ["0x1B71C"]},
                    {**call_cp, "exe_sha256": "wrong"},
                    {**call_cp, "input_chain": ["0x1B71C"]},
                    # 輪詢段可能剛讀到鍵；區段之後與非指令邊界也不接受。
                    {**cp, "eip": "0x16CF3"}, {**cp, "eip": "0x16CF8"},
                    {**cp, "eip": "0x16CFA"}, {**cp, "eip": "0x16D1A"},
                    {**cp, "eip": "0x16D01"},
                    {**cp, "exe_sha256": "wrong"}, {**cp, "exe_sha256": None},
                    {**cp, "eip": None},
                    {**cp, "input_chain": ["0x1B71C"]},
                    {**cp, "eip": "0x4DFCC", "input_chain": ["0x1ACEE", "0x16D0A"]}):
            point = vp.compare_node([action], remake, bad, 1894)
            self.assertEqual(point["status"], "unknown_oracle_ui")
            self.assertFalse(vp.node_gate_ok([point], {"ok": True}, [remake]))
        point = vp.compare_node([action], {**remake, "ui": "cursor"}, cp, 1894)
        self.assertEqual(point["status"], "node_differ")
        for marker, ui in [("0x117AE", "target"), ("0x17B0B", "status"), ("0x2CE08", "town")]:
            point = vp.compare_node([action], remake, {**cp, "input_chain": cp["input_chain"] + [marker]}, 1894)
            self.assertEqual(point["oracle_ui"], ui)
            self.assertEqual(point["status"], "node_differ")

    def test_attack_result_dialogue_owner_is_independent_of_remake_ui(self):
        # 原版正常r6 seq2254。此處保留精確來源鏈，不能直接採remake的ui。
        cp = {"exe_sha256": "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f",
              "input_chain": ["0x165A7", "0x16D66", "0x1ACEE", "0x1B71C",
                              "0x18FEF", "0x11ED9", "0x36CE0", "0x13A61",
                              "0x1317A", "0x18A87"]}
        action = {"kind": "attack_result", "seq": 2254}
        remake = {"kind": "attack_result", "ui": "dialogue"}
        result = vp.compare_node([action], remake, cp, 2254)
        self.assertEqual(result["status"], "ok")
        self.assertEqual(result["oracle_ui"], "dialogue")
        wrong = vp.compare_node([action], {**remake, "ui": "cursor"}, cp, 2254)
        self.assertEqual(wrong["status"], "node_differ")
        rejected = vp.compare_node([action], remake, {**cp, "exe_sha256": "wrong"}, 2254)
        self.assertEqual(rejected["status"], "unknown_oracle_ui")


    def test_stage_phase_requires_completed_vga_copy(self):
        checkpoint = {"steps": 4, "eip": "0x4DF45", "exe_sha256":
                      "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f"}
        loader = {"step": 1, "eip": "0x24D48", "eax": "0x1",
                  "stack": ["0x0", "0x0", "0x10842", "0x0"]}
        rotation = {"step": 2, "eip": "0x24D48", "eax": "0x2",
                    "stack": ["0x0", "0x0", "0x120B6", "0x0"]}
        present = {"step": 3, "eip": "0x11EED",
                   "stack": ["0x11D3B", "0xA0504", "0x140", "0x14CCC4", "0x1C8", "0x138", "0xC0"]}
        pending = {**rotation, "step": 4}
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "runner.json").write_text(json.dumps({"eip_trace_window":
                {"from_step": 0, "to_step": 0, "max_entries": 100}}))

            def check(entries, recorded=3):
                (root / "eip-trace.jsonl").write_text("\n".join(map(json.dumps, entries)))
                return vp.stage_trace_metadata(root, checkpoint, recorded)

            result = check([loader, rotation, present, pending])
            self.assertTrue(result["stage_phase_match"])
            self.assertEqual(result["original_stage_work_offset"], 5)
            # #155: 0x24DBB rotates stage memory after the last complete VGA copy.
            checkpoint["eip"] = "0x24DBB"
            result = check([loader, rotation, present, pending])
            self.assertTrue(result["stage_phase_match"])
            self.assertEqual(result["original_stage_row_offset"], 3)
            self.assertEqual(result["original_stage_work_offset"], 5)
            self.assertFalse(check([loader, rotation, pending])["stage_phase_match"])
            self.assertFalse(check([loader, rotation, present, pending], 5)["stage_phase_match"])
            self.assertFalse(check([loader, rotation, {**present, "step": 5}])["stage_phase_match"])
            self.assertFalse(check([loader, rotation, {**present, "stack":
                ["0x11D3B", "0xA0000", "0x140", "0x14CCC4", "0x1C8", "0x138", "0xC0"]}])["stage_phase_match"])
            self.assertFalse(check([loader, rotation, present, {**loader, "step": 4}])["stage_phase_match"])
            foreign = {**present, "step": 4, "stack":
                       ["0x12F57", "0xA0504", "0x140", "0x14D3E4", "0x1C8", "0x138", "0xC0"]}
            self.assertFalse(check([loader, rotation, present, foreign])["stage_phase_match"])
            selection = {**present, "step": 4, "stack":
                         ["0x18C5D", "0xA0504", "0x140", "0x14CCC4", "0x1C8", "0x138", "0xC0"]}
            self.assertTrue(check([loader, rotation, present, selection])["stage_phase_match"])

    def test_deferred_viewport_uses_image_publication(self):
        cp = {"steps": 4, "eip": "0x37415", "frame_deferred": True,
              "input_chain": ["0x11ED9", "0x18C5D"],
              "exe_sha256": "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f"}
        loader = {"step": 1, "eip": "0x24D48", "eax": "0x1",
                  "stack": ["0x0", "0x0", "0x10842", "0x0"]}
        rotation = {**loader, "step": 2, "eax": "0x2",
                    "stack": ["0x0", "0x0", "0x120B6", "0x0"]}
        present = {"step": 3, "eip": "0x11EED",
                   "stack": ["0x11D3B", "0xA0504", "0x140", "0x14CCC4", "0x1C8", "0x138", "0xC0"]}
        pending = {**rotation, "step": 4}
        completed = {**present, "step": 5, "stack": ["0x18C5D"] + present["stack"][1:]}
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "runner.json").write_text(json.dumps({"eip_trace_window":
                {"from_step": 0, "to_step": 0, "max_entries": 100}}))
            def check(rows, recorded=5):
                (root / "eip-trace.jsonl").write_text("\n".join(map(json.dumps, rows)))
                return vp.stage_trace_metadata(root, cp, recorded)
            rows = [loader, rotation, present, pending, completed]
            result = check(rows)
            self.assertTrue(result["stage_phase_match"], result)
            self.assertEqual(result["stage_state_steps"], 4)
            self.assertEqual(result["stage_frame_steps"], 5)
            self.assertFalse(check(rows[:-1])["stage_phase_match"])
            for slot, value in [(0, "0x19D59"), (1, "0xA0000"), (3, "0x14D3E4")]:
                stack = list(completed["stack"])
                stack[slot] = value
                self.assertFalse(check(rows[:-1] + [{**completed, "stack": stack}])["stage_phase_match"])
            cp["frame_deferred"] = False
            self.assertTrue(check(rows, 3)["stage_phase_match"])
            cp["frame_deferred"] = True
            cp["input_chain"] = ["0x11ED9", "0x12103"]
            self.assertTrue(check(rows, 3)["stage_phase_match"])

    def test_stage_rebind_requires_completed_native_viewport_witness(self):
        evidence = json.loads((vp.ROOT / "docs/data/ida/fd2_ch24_stage_runtime_20261003.json").read_text())
        correction = next(c for c in evidence["corrections"] if c["issue"] == "#150")
        change = correction["runtime"]["normal_source_changes"][0]
        before, after = change["before"], change["after"]
        loader = {"step": 1, "eip": "0x24D48", "eax": "0x1",
                  "stack": ["0x0", "0x0", "0x10842", "0x0"]}
        rotation = {"step": before["step"] + 1, "eip": "0x24D48", "eax": "0x2",
                    "stack": ["0x0", "0x0", "0x120B6", "0x0"]}
        checkpoint = {"steps": after["step"], "eip": "0x4DF2C",
                      "exe_sha256": "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f"}
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "runner.json").write_text(json.dumps({"eip_trace_window":
                {"from_step": 0, "to_step": 0, "max_entries": 100}}))
            def check(entries, recorded=3):
                (root / "eip-trace.jsonl").write_text("\n".join(map(json.dumps, entries)))
                return vp.stage_trace_metadata(root, checkpoint, recorded)
            result = check([loader, before, rotation, after])
            self.assertTrue(result["stage_phase_match"], result)
            self.assertEqual(result["original_stage_row_offset"], 3)
            foreign = {**after, "stack": ["0x12F57"] + after["stack"][1:]}
            self.assertFalse(check([loader, before, rotation, foreign])["stage_phase_match"])
            foreign["step"] = before["step"] + 2
            self.assertTrue(check([loader, before, rotation, foreign, after])["stage_phase_match"])
            for src in ("0x0", "garbage", "0x100000000"):
                bad = {**after, "stack": after["stack"][:3] + [src] + after["stack"][4:]}
                self.assertFalse(check([loader, before, rotation, bad])["stage_phase_match"])
            old = {**before, "step": after["step"] + 1,
                   "stack": ["0x18C5D"] + before["stack"][1:]}
            checkpoint["steps"] += 1
            self.assertFalse(check([loader, before, rotation, after, old])["stage_phase_match"])

    def test_preparation_save_rejects_partial_write_or_missing_owner(self):
        action = {"before_seq": 37, "seq": 55}
        exe = "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f"
        before = {"exe_sha256": exe, "input_chain": ["0x2CC76"], "dos_file_calls": []}
        after = {"exe_sha256": exe, "input_chain": ["0x3009C", "0x2CCBB"],
                 "dos_file_calls": [{"op": "write", "path": "FD2.SAV", "handled": True,
                                     "carry": False, "written_bytes": 22987}]}
        with tempfile.TemporaryDirectory() as tmp:
            run = Path(tmp)
            (run / "checkpoint-0037.json").write_text(json.dumps(before))
            (run / "checkpoint-0055.json").write_text(json.dumps(after))
            self.assertTrue(vp.preparation_save_proof(action, run))
            for invalid in [
                    {**after, "input_chain": ["0x3009C"]},
                    {**after, "dos_file_calls": []},
                    {**after, "dos_file_calls": [{**after["dos_file_calls"][0], "written_bytes": 22528}]},
                    {**after, "dos_file_calls": [{**after["dos_file_calls"][0], "carry": True}]}]:
                (run / "checkpoint-0055.json").write_text(json.dumps(invalid))
                self.assertFalse(vp.preparation_save_proof(action, run))

    def test_preparation_save_is_planned_and_independently_compared(self):
        plan = [{"preparation_save": True}]
        action = {"kind": "preparation_save", "seq": 55}
        cp = {"kind": "preparation_save", "ui": "record_slots"}
        self.assertFalse(vp.plan_completion(plan, [], [cp])["ok"])
        self.assertFalse(vp.plan_completion(plan, [action], [])["ok"])
        self.assertTrue(vp.plan_completion(plan, [action], [cp])["ok"])
        point = vp.compare_node([action], cp, {"input_chain": ["0x3009C", "0x2CCBB"]}, 55)
        self.assertEqual(point["status"], "ok")
        point = vp.compare_node([action], {**cp, "ui": "preparation"},
                                {"input_chain": ["0x3009C", "0x2CCBB"]}, 55)
        self.assertEqual(point["status"], "node_differ")

    def test_nodes_use_original_input_owner_and_reject_real_ch20_mismatches(self):
        for seq, kind, chain, remake_ui in [
            (1094, "secret_shop", ["0x2D7D1", "0x2CF39"], "town"),
            (593, "attack_result", ["0x117AE", "0x18F7B"], "cursor"),
        ]:
            with self.subTest(seq=seq):
                cp = {"kind": kind, "ui": remake_ui, "oracle_seq": seq}
                point = vp.compare_node([{"kind": kind, "seq": seq}], cp,
                                        {"input_chain": chain}, seq)
                self.assertEqual(point["status"], "node_differ")
                self.assertNotEqual(point["oracle_family"], point["remake_family"])
                self.assertFalse(vp.node_gate_ok([point], {"ok": True}, [cp]))

    def test_matching_original_marks_and_service_family(self):
        point = vp.compare_node([{"kind": "attack", "seq": 10}],
                                {"kind": "attack_armed", "ui": "target"},
                                {"input_chain": ["0x117AE", "0x18F7B"]}, 10)
        self.assertEqual(point["status"], "ok")
        self.assertEqual(point["oracle_kind"], "attack")
        self.assertEqual(point["oracle_comparable_kind"], "attack_armed")
        for kind, ui, chain in [
            ("battle_start", "cursor", ["0x117F8"]),
            ("town_after_battle", "town", ["0x2CE08"]),
            ("party_selection", "preparation", ["0x31A2E"]),
        ]:
            point = vp.compare_node([{"kind": "mark", "label": kind, "seq": 10}],
                                    {"kind": kind, "ui": ui}, {"input_chain": chain}, 10)
            self.assertEqual(point["status"], "ok")
        for ui in ("shop", "church", "hotel"):
            point = vp.compare_node([{"kind": "town_enter", "seq": 10}],
                                    {"kind": "town_enter", "ui": ui},
                                    {"input_chain": ["0x2D7D1"]}, 10)
            self.assertEqual(point["status"], "ok")
            self.assertEqual(point["oracle_ui"], "shop")
            self.assertEqual(point["oracle_family"], "service")
            self.assertTrue(vp.node_gate_ok([point], {"ok": True}, []))

    def test_generic_mark_prefix_requires_original_label_and_ui(self):
        action = {"kind": "mark", "label": "round_5", "seq": 10}
        cp = {"kind": "mark:round_5", "ui": "cursor"}
        owner = {"input_chain": ["0x117F8"]}
        point = vp.compare_node([action], cp, owner, 10)
        self.assertEqual(point["status"], "ok")
        self.assertEqual(point["oracle_kind"], "round_5")
        self.assertEqual(point["oracle_comparable_kind"], "mark:round_5")
        for original, remake in [
            ({**action, "label": "round_4"}, cp),
            ({**action, "label": ""}, cp),
            ({**action, "kind": "round_5"}, cp),
            (action, {**cp, "ui": "preparation"}),
        ]:
            point = vp.compare_node([original], remake, owner, 10)
            self.assertEqual(point["status"], "node_differ")
            self.assertFalse(vp.node_gate_ok([point], {"ok": True}, [remake]))

    def test_unknown_ui_missing_action_and_wrong_mark_fail_closed(self):
        cp = {"kind": "battle_start", "ui": "cursor"}
        acts = [{"kind": "mark", "label": "battle_start", "seq": 10}]
        known = {"input_chain": ["0x117F8"]}
        for actions, original, status in [
            (acts, {"input_chain": []}, "unknown_oracle_ui"),
            ([], known, "missing_oracle_action"),
            ([{"kind": "mark", "label": "wrong", "seq": 10}], known, "node_differ"),
            (acts, None, "missing_oracle_checkpoint"),
        ]:
            point = vp.compare_node(actions, cp, original, 10)
            self.assertEqual(point["status"], status)
            self.assertFalse(vp.node_gate_ok([point], {"ok": True}, []))

    def test_cross_time_points_are_explicit_and_cannot_pass_alone(self):
        points = []
        for kind in ("shop_menu", "end_turn", "after_enemy_phase", "enemy_phase_start", "town_save"):
            point = vp.compare_node([], {"kind": kind, "ui": "shop"},
                                    {"input_chain": ["0x2CE08"]}, 10)
            self.assertEqual(point["status"], "not_comparable")
            self.assertIn("reason", point)
            self.assertNotIn("oracle_family", point)
            points.append(point)
        points.append(vp.compare_node([], {"kind": "end", "ui": "shop"}, None, None))
        self.assertFalse(vp.node_gate_ok(points, {"ok": True}, []))
        point = vp.compare_node([{"kind": "wait", "seq": 10}], {"kind": "wait", "ui": "cursor"},
                                {"input_chain": ["0x117F8"]}, 10)
        self.assertFalse(vp.node_gate_ok([point], {"ok": False}, []))
        self.assertFalse(vp.node_gate_ok([point], {"ok": True}, [{"note": "divergence: rejected"}]))
        self.assertFalse(vp.node_gate_ok([point], {"ok": True}, [{"kind": "runtime_error"}]))

    def test_before_next_index_writer_keeps_partial_window_metadata(self):
        writer = {"eip": "0x4E014", "phase": 0, "completed_entries": 7,
                  "registers": [0xe723, 9, 0x3c8, 0, 0, 0, 0x60018, 0]}
        result = vp.palette_cycle_metadata({"palette_cycle_phase": 0, "palette_cycle_write": writer})
        self.assertEqual(result["palette_cycle_write"], writer)
        self.assertIn("新舊raw窗口", result["palette_cycle_source"])
        for invalid in (0, 16):
            result = vp.palette_cycle_metadata({"palette_cycle_phase": 0,
                                               "palette_cycle_write": {**writer, "completed_entries": invalid}})
            self.assertIn("未知", result["palette_cycle_source"])

    def test_partial_palette_writer_is_not_reported_as_complete_phase(self):
        writer = {"eip": "0x4E01F", "phase": 6, "completed_entries": 4,
                  "registers": [0xe323, 13, 0x3c9, 0xc2, 0x55524, 0xffffffff, 0x60021, 0]}
        result = vp.palette_cycle_metadata({"palette_cycle_phase": 6, "palette_cycle_write": writer})
        self.assertEqual(result["palette_cycle_write"], writer)
        self.assertIn("新舊raw窗口", result["palette_cycle_source"])
        self.assertNotIn("完整匹配已證實raw窗口", result["palette_cycle_source"])
        wrong = {**writer, "eip": "0x16D05"}
        result = vp.palette_cycle_metadata({"palette_cycle_phase": 6, "palette_cycle_write": wrong})
        self.assertIn("未知", result["palette_cycle_source"])
        self.assertNotIn("palette_cycle_phase", result)

    def test_rejected_action_fails_even_when_unit_state_matches(self):
        cp = {"kind": "move", "oracle_seq": 3847, "units": [],
              "note": "divergence: 原版接受、重製端拒絕"}
        failures = vp.replay_divergences([cp, {"kind": "wait", "note": "skipped after divergence"},
                                        {"kind": "move", "note": "rng_synced"}])
        self.assertEqual(len(failures), 1)
        self.assertEqual(failures[0]["status"], "remake_divergence")
        self.assertEqual(failures[0]["seq"], 3847)

    @unittest.skipIf(vp.Image is None, "需要容器內 Pillow")
    def test_frame_diff_keeps_exact_rgb_count_and_inclusive_bounds(self):
        with tempfile.TemporaryDirectory() as root:
            a = vp.Image.new("RGB", (320, 200), (10, 20, 30))
            b = a.copy()
            pa, pb = Path(root) / "a.png", Path(root) / "b.png"
            a.save(pa)
            b.save(pb)
            self.assertEqual(vp.frame_diff(pa, pb), (0, []))
            for at, color in [((0, 0), (11, 20, 30)), ((319, 199), (10, 21, 30)),
                              ((12, 47), (10, 20, 31)), ((20, 80), (11, 21, 31))]:
                b.putpixel(at, color)
            b.save(pb)
            self.assertEqual(vp.frame_diff(pa, pb), (4, [0, 0, 319, 199]))
            # 密集差異也與原先逐點 RGB 比較完全一致。
            b = vp.Image.new("RGB", (320, 200), (10, 20, 31))
            b.save(pb)
            self.assertEqual(vp.frame_diff(pa, pb), (64000, [0, 0, 319, 199]))

    def test_truncated_plan_cannot_pass_without_postbattle_and_save(self):
        plan = [{"mark": "battle_start"}, {"mark": "town_after_battle"},
                {"town_save": True}, {"secret_shop": {"key": "alt-f2"}}]
        actions = [{"kind": "mark", "label": "battle_start"}]
        result = vp.plan_completion(plan, actions)
        self.assertFalse(result["ok"])
        self.assertEqual(result["missing"],
                         {"mark:town_after_battle": 1, "town_save": 1, "secret_shop": 1})
        actions += [{"kind": "mark", "label": "town_after_battle"},
                    {"kind": "town_save"}, {"kind": "secret_shop"}]
        self.assertTrue(vp.plan_completion(plan, actions)["ok"])
        result = vp.plan_completion(plan, actions, [{"kind": "battle_start"}])
        self.assertFalse(result["ok"])
        self.assertIn("town_save", result["remake_missing"])

    def test_repeated_planned_marks_require_each_occurrence(self):
        plan = [{"mark": "checkpoint"}, {"mark": "checkpoint"}]
        actions = [{"kind": "mark", "label": "checkpoint"}]
        self.assertEqual(vp.plan_completion(plan, actions)["missing"], {"mark:checkpoint": 1})
        self.assertEqual(vp.plan_completion([{"mark": "checkpoint", "repeat": 3}], actions)["missing"],
                         {"mark:checkpoint": 2})

    def test_after_enemy_phase_pairs_with_the_next_action(self):
        actions = [{"kind": "end_turn", "seq": 50}, {"kind": "select", "seq": 80}, {"kind": "move", "seq": 95}]
        self.assertEqual(vp.pair_oracle_seq(actions, {"kind": "after_enemy_phase", "oracle_seq": 50}), 80)
        self.assertEqual(vp.pair_oracle_seq(actions, {"kind": "move", "oracle_seq": 95}), 95)
        self.assertIsNone(vp.pair_oracle_seq(actions, {"kind": "after_enemy_phase", "oracle_seq": 95}))
        self.assertIsNone(vp.pair_oracle_seq(actions, {"kind": "town_loaded", "oracle_seq": 0}))

    def test_after_enemy_phase_frames_are_not_compared(self):
        self.assertFalse(vp.frame_comparable({"kind": "after_enemy_phase", "frame": "remake-0003-p0.png"}))
        self.assertTrue(vp.frame_comparable({"kind": "select", "frame": "remake-0005-p0.png"}))

    def test_after_enemy_phase_pairs_before_clear_injection(self):
        actions = [{"kind": "end_turn", "seq": 1022},
                   {"kind": "force_enemy_clear", "seq": 1074}]
        self.assertEqual(vp.pair_oracle_seq(actions, {"kind": "after_enemy_phase", "oracle_seq": 1022}), 1073)
        self.assertEqual(vp.pair_oracle_seq(actions, {"kind": "force_enemy_clear", "oracle_seq": 1074}), 1074)

    def test_dead_oracle_units_are_dropped(self):
        cp = {"units": [{"camp": 0, "x": 1, "y": 2, "hp": 0}, {"camp": 2, "x": 3, "y": 4, "hp": 9}]}
        self.assertEqual(vp.oracle_units(cp), {(2, 3, 4)})
        self.assertEqual(vp.oracle_hp(cp), {(2, 3, 4): 9})

    def test_shop_menu_compares_gold_before_the_sale(self):
        actions = [{"kind": "shop_sell", "seq": 1097, "gold_before": 2000, "gold_after": 2037}]
        self.assertEqual(vp.oracle_gold_for(actions, 1097, "shop_menu", {"gold": 2037}), 2000)
        self.assertEqual(vp.oracle_gold_for(actions, 1097, "shop_sell", {"gold": 2037}), 2037)
        self.assertEqual(vp.oracle_gold_for([], 1097, "shop_menu", {"gold": 2037}), 2037)

    def test_save_gate_compares_whole_file_hashes(self):
        h = "a" * 64
        acts = [{"kind": "town_save", "save_sha256": h}]
        self.assertEqual(vp.save_gate_entry(acts, [{"note": f"save_sha256={h}"}], "")["status"], "ok")
        self.assertEqual(vp.save_gate_entry(acts, [{"note": "save_sha256=" + "b" * 64}], "")["status"], "fail")
        self.assertEqual(vp.save_gate_entry(acts, [{"note": "原版槽寫回失敗：x"}], "24")["status"], "blocked")
        self.assertEqual(vp.save_gate_entry(acts, [{"note": "原版槽寫回失敗：x"}], "")["status"], "fail")
        self.assertEqual(vp.save_gate_entry([], [], "")["status"], "not_sampled")

    def test_remake_units_keep_camp_code(self):
        cp = {"units": [{"camp": 2, "x": 3, "y": 4, "hp": 9, "identity": 0, "acted": 0}]}
        self.assertEqual(vp.remake_units(cp), {(2, 3, 4)})


class StartFlowProof(unittest.TestCase):
    def fixture(self, root):
        oracle, remake = root / "oracle", root / "remake"
        oracle.mkdir(); remake.mkdir()
        boot = {"exe_sha256": "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f",
                "input_chain": ["0x1FE60"], "kbd_reads": 0, "kbd_pending": 0, "state_injections": []}
        original = {"input_chain": ["0x117F8"], "kbd_reads": 118, "state_injections": []}
        calls = []
        bank = None
        source = Path(vp.__file__).resolve().parents[1] / "docs/data/chapter_beats/ch00_pre.json"
        for beat in json.loads(source.read_text())["beats"]:
            if beat["op"] == "loadch_var": bank = int(beat["chapter"], 16) + 1
            elif beat["op"] == "dialog": calls.append((f"FDTXT_{bank:03d}", beat["args"][1]))
        lines = [{"source": bank, "string": string} for bank, string in calls for _ in range(5)]
        lines = [dict(lines[0]), dict(lines[0]), *lines]
        proof = {"seed": "4", "presses": 118, "lines": lines,
                 "player_control": {"node": "battle_ch01", "turn": 1}}
        key, caller = "enter", "0x25F17"
        def write():
            (oracle / "checkpoint-0000.json").write_text(json.dumps(boot))
            (oracle / "checkpoint-0191.json").write_text(json.dumps(original))
            (oracle / "control-history.jsonl").write_text(json.dumps({"seq": 1, "key": key}) + "\n")
            (oracle / "eip-trace.jsonl").write_text(json.dumps({"eip": "0x3231B", "stack": [caller]}) + "\n")
            (remake / "start-entry.json").write_text(json.dumps(proof))
            (remake / "replay-settings.json").write_text(json.dumps({"entry_mode": "start"}))
        write()
        return (oracle, remake, [{"kind": "mark", "label": "battle_start", "seq": 191}]), boot, original, proof, write

    def test_complete_normal_start_source_passes(self):
        with tempfile.TemporaryDirectory() as tmp:
            args, *_ = self.fixture(Path(tmp))
            self.assertTrue(vp.start_flow_report(*args)["ok"])

    def test_load_missing_proof_and_changed_story_cannot_pass(self):
        for fault in ("load", "missing", "story", "presses", "entry_injection", "title"):
            with self.subTest(fault=fault), tempfile.TemporaryDirectory() as tmp:
                args, boot, original, proof, write = self.fixture(Path(tmp))
                if fault == "story": proof["lines"][0]["source"] = "wrong"
                elif fault == "presses": original["kbd_reads"] = 119
                elif fault == "entry_injection": original["state_injections"] = [{"kind": "hp_lock"}]
                elif fault == "title": boot["input_chain"] = ["0x117F8"]
                write()
                if fault == "load": (args[0] / "control-history.jsonl").write_text('{"seq":1,"key":"down"}\n')
                elif fault == "missing": (args[1] / "start-entry.json").unlink()
                self.assertFalse(vp.start_flow_report(*args)["ok"])


class EndingFlowProof(unittest.TestCase):
    def test_terminal_writer_is_distinct_from_same_sequence_plan_mark(self):
        writer = {"kind": "ending_terminal"}
        mark = {"kind": "mark", "label": "ending_terminal"}
        self.assertEqual(vp.comparable_action_kind(writer, "ending_terminal"), "ending_terminal")
        self.assertIsNone(vp.comparable_action_kind(mark, "ending_terminal"))
        self.assertEqual(vp.comparable_action_kind(mark, "mark:ending_terminal"), "mark:ending_terminal")

    def fixture(self, root):
        oracle, remake = root / "oracle", root / "remake"
        oracle.mkdir(); remake.mkdir()
        (oracle / "FD2.SAV").write_bytes(b"unchanged-slot")
        (remake / "FD2.SAV").write_bytes(b"unchanged-slot")
        sha = vp.sha256_file(oracle / "FD2.SAV")
        units, consumed = [], []
        for i in range(31):
            raw = bytearray(80)
            if i < 27:
                raw[6], raw[7], raw[8], raw[32] = 2, i, i, 1
                consumed.append([2, i, i, 1])
            else:
                raw[5] = 1
            units.append({"raw_hex": raw.hex()})
        calls = ["0x25757", "0x257DB", "0x25816", "0x25921", "0x25968", "0x2BCE5", "0x2C548", "0x2C66C", "0x2C194", "0x2C2A6", "0x2C33B"]
        trace = [{"eip": call, **({"frame_units_valid": True, "unit_count": 31, "units": units} if call == "0x2C548" else {})} for call in calls]
        terminal = {"eip": "0x25975", "exe_sha256": "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f", "dos_file_calls": [], "state_injections": []}
        lines = [{"source": source, "string": index} for source, index, count in [("FDTXT_030", 9, 8), ("FDTXT_030", 10, 18), ("FDTXT_031", 0, 13), ("FDTXT_031", 1, 3)] for _ in range(count)]
        proof = {"handler_chapter": 30, "runtime_record_count": 31, "persistent_count": 27,
                 "records_2c548_consumed": consumed, "post_story_trace": {"lines": lines},
                 "ending_dialogue_blocks": [{"source_dat": "FDTXT_031", "string_index": i, "count": 1} for i in range(2, 8)],
                 "terminal": True, "terminal_owner": "presentingCampaignTerminal", "save_sha256_before": sha, "save_sha256_after": sha}
        def write():
            (oracle / "eip-trace.jsonl").write_text("".join(json.dumps(row)+"\n" for row in trace))
            (oracle / "current.json").write_text(json.dumps(terminal))
            (remake / "ending-flow.json").write_text(json.dumps(proof))
        write()
        args = (oracle, remake, oracle / "FD2.SAV", {"output_sha256": sha}, [{"kind": "ending_terminal", "stable_boundaries": 3}])
        return args, trace, terminal, proof, write

    def test_complete_source_bound_flow_and_unchanged_save_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            args, *_ = self.fixture(Path(tmp))
            self.assertTrue(vp.ending_flow_report(*args)["ok"])

    def test_missing_or_changed_source_cannot_pass(self):
        for fault in ("roster", "write", "call_order", "text", "terminal", "save"):
            with self.subTest(fault=fault), tempfile.TemporaryDirectory() as tmp:
                args, trace, terminal, proof, write = self.fixture(Path(tmp))
                if fault == "roster": proof["records_2c548_consumed"][0][3] = 99
                elif fault == "write": terminal["dos_file_calls"] = [{"op": "write", "path": "FD2.SAV"}]
                elif fault == "call_order": trace[1], trace[2] = trace[2], trace[1]
                elif fault == "text": proof["post_story_trace"]["lines"][0]["source"] = "FDTXT_029"
                elif fault == "terminal": terminal["eip"] = "0x2C548"
                elif fault == "save": (args[1] / "FD2.SAV").write_bytes(b"changed")
                write()
                self.assertFalse(vp.ending_flow_report(*args)["ok"])


if __name__ == "__main__":
    unittest.main()
