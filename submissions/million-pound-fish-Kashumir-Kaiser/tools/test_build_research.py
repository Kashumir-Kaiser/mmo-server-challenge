"""Owner-run checks of build research helpers, without compiling the server."""
import json
from pathlib import Path
import tempfile
import unittest

from bench import digest
from budget_build import checked_profile
from kernel_probe import choose
from research_host import identity_key


class ProbeSelection(unittest.TestCase):
    def fixture(self, scalar, avx2, avx512):
        rows = []
        for scene in ("sparse", "dense"):
            for name, vals in (("scalar", scalar), ("avx2", avx2), ("avx512", avx512)):
                for round_no, ns in enumerate(vals):
                    rows.append(dict(scene=scene, kernel=name, round=round_no, ns_per_lane=ns))
        return dict(supported=["scalar", "avx2", "avx512"], auto="avx2",
                    rounds=3, rows=rows)

    def test_clear_gain(self):
        result = self.fixture([10, 10, 10], [5, 5, 5], [3, 3, 3])
        self.assertEqual(choose(result, "auto", .03)[0], "avx512")

    def test_noise_keeps_control(self):
        result = self.fixture([10, 10, 10], [5, 5, 5], [4, 5, 6])
        self.assertEqual(choose(result, "auto", .03)[0], "auto")

    def test_incomplete_sample(self):
        result = self.fixture([10, 10, 10], [5, 5, 5], [3, 3, 3])
        result["rows"].pop()
        with self.assertRaises(ValueError):
            choose(result, "auto", .03)

    def test_cache_key_order_and_config(self):
        self.assertEqual(identity_key(dict(a=1,b=2)), identity_key(dict(b=2,a=1)))
        self.assertNotEqual(identity_key(dict(a=1,b=2)), identity_key(dict(a=1,b=3)))


class SavedProfile(unittest.TestCase):
    def test_profile_identity_and_hash(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            profile, bot, terrain = (root / f for f in ("merged.profdata", "bot", "terrain"))
            for path in (profile, bot, terrain):
                path.write_bytes(path.name.encode())
            identity = dict(source_status="", source_commit="test")
            runtime, context = dict(TIDE_AOI="auto"), dict(workers=4)
            manifest = {
                "profile_build_identity": identity, "runtime_settings": runtime,
                "training_context": context, "bot_sha256": digest(bot),
                "terrain_sha256": digest(terrain),
                "merged_profile": {"sha256": digest(profile)},
                "scenes": [{"name": "smoke"}], "args": {"train_seeds": [42]},
                "training": [{"accepted": True, "scene": {"name": "smoke"}, "seed": 42}],
            }
            path = root / "manifest.json"
            path.write_text(json.dumps(manifest))
            self.assertTrue(checked_profile(path, profile, identity, runtime, context, bot, terrain)["bot_verified"])
            with self.assertRaises(ValueError):
                checked_profile(path, profile, {**identity, "source_commit": "other"}, runtime, context, bot, terrain)
            with self.assertRaises(ValueError):
                checked_profile(path, profile, identity, runtime, {"workers": 8}, bot, terrain)
            manifest["training"] = []
            path.write_text(json.dumps(manifest))
            with self.assertRaises(ValueError):
                checked_profile(path, profile, identity, runtime, context, bot, terrain)
            manifest["training"] = [{"accepted": True, "scene": {"name": "smoke"}, "seed": 42}]
            path.write_text(json.dumps(manifest))
            profile.write_bytes(b"changed")
            with self.assertRaises(ValueError):
                checked_profile(path, profile, identity, runtime, context, bot, terrain)


if __name__ == "__main__":
    unittest.main()
