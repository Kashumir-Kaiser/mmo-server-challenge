#!/usr/bin/env python3
"""Build, train and compare local LLVM PGO servers. Never used by build.sh."""
import argparse
import datetime as dt
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys

from bench import PROFILES

ENTRY = Path(__file__).resolve().parents[1]
ROOT = ENTRY.parents[1]
BENCH = ENTRY / "tools/bench.py"

def output(cmd, env=None):
    return subprocess.check_output(cmd, cwd=ENTRY, env=env, text=True).strip()

def run(cmd, env=None):
    print("+ " + shlex.join(map(str, cmd)), flush=True)
    subprocess.run(list(map(str, cmd)), cwd=ENTRY, env=env, check=True)

def positive(s):
    n = int(s)
    if n < 1:
        raise argparse.ArgumentTypeError("must be positive")
    return n

def host_triple(version):
    return next(line.split(": ", 1)[1] for line in version.splitlines()
                if line.startswith("host: "))

def build(out, host, flags, base_env):
    env = base_env.copy()
    env["CARGO_TARGET_DIR"] = str(out)
    # Cargo's encoded flags preserve paths with spaces without shell splitting.
    env.pop("RUSTFLAGS", None)
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    run(["cargo", "build", "--release", "--locked", "--target", host,
         "-p", "tide-server"], env)
    binary = out / host / "release/tide-server"
    if not binary.is_file():
        raise RuntimeError(f"missing built server: {binary}")
    return binary

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--self-test", action="store_true")
    p.add_argument("--target-cpu", default="generic",
                   help="generic, native, or a supported LLVM target CPU")
    p.add_argument("--lto", choices=["fat", "thin", "off"], default="fat")
    p.add_argument("--codegen-units", type=positive, default=1)
    p.add_argument("--opt-level", type=int, choices=[2,3], default=3)
    p.add_argument("--runtime-profile", choices=[x for x in PROFILES if x != "baseline"],
                   default="default")
    p.add_argument("--train-count", type=positive, default=500)
    p.add_argument("--train-secs", type=positive, default=60)
    p.add_argument("--train-seeds", nargs="+", type=positive, default=[42,617,2027])
    p.add_argument("--eval-count", type=positive, default=2000)
    p.add_argument("--eval-secs", type=positive, default=300)
    p.add_argument("--eval-seeds", nargs="+", type=positive, default=[84,9182])
    p.add_argument("--skip-eval", action="store_true")
    p.add_argument("--port", type=positive, default=7300)
    p.add_argument("--bot", type=Path, default=ROOT / "target/release/tide-bot")
    p.add_argument("--server-cpus")
    p.add_argument("--bot-cpus")
    p.add_argument("--workers", type=positive)
    p.add_argument("--senders", type=int)
    p.add_argument("--bot-threads", type=positive)
    for role in ("fan","io","send","sim","fish"):
        p.add_argument("--pin-"+role)
    p.add_argument("--out", type=Path, default=ENTRY / "results/pgo" /
                   dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ"))
    a = p.parse_args()
    if a.self_test:
        assert host_triple("rustc 1.100.1\nhost: x86_64-unknown-linux-gnu\nLLVM version: 22") == "x86_64-unknown-linux-gnu"
        print("PGO argument helper: PASS")
        return 0
    if not sys.platform.startswith("linux"):
        p.error("use Linux or WSL2")
    if (len(set(a.train_seeds)) != len(a.train_seeds)
        or len(set(a.eval_seeds)) != len(a.eval_seeds)
        or set(a.train_seeds) & set(a.eval_seeds)):
        p.error("training and evaluation seeds must be unique and disjoint")
    if any(seed >= 1 << 64 for seed in a.train_seeds + a.eval_seeds):
        p.error("seeds must fit u64")
    if a.port > 65520 or (a.senders is not None and a.senders < 0):
        p.error("invalid port or sender count")
    out = a.out.resolve()
    bot = a.bot.resolve()
    if not bot.is_file():
        p.error(f"build the unmodified upstream tide-bot first: {bot}")
    version = output(["rustc","-vV"])
    host = host_triple(version)
    sysroot = Path(output(["rustc","--print","sysroot"]))
    profdata = sysroot / "lib/rustlib" / host / "bin/llvm-profdata"
    if not profdata.is_file():
        p.error("matching LLVM tools missing; run rustup component add llvm-tools-preview")
    out.mkdir(parents=True, exist_ok=False)
    raw = out / "raw"
    raw.mkdir()
    merged = out / "merged.profdata"
    env = os.environ.copy()
    env.pop("LLVM_PROFILE_FILE", None)
    env.pop("TIDE_PGO_TRAIN", None)
    env.pop("LD_PRELOAD", None)
    env.pop("CARGO_BUILD_RUSTFLAGS", None)
    env.pop("CARGO_BUILD_TARGET", None)
    env["CARGO_PROFILE_RELEASE_LTO"] = a.lto
    env["CARGO_PROFILE_RELEASE_CODEGEN_UNITS"] = str(a.codegen_units)
    env["CARGO_PROFILE_RELEASE_OPT_LEVEL"] = str(a.opt_level)
    flags = ["-C", f"target-cpu={a.target_cpu}"]
    (out / "build-config.json").write_text(json.dumps({
        "rustc": version, "llvm_profdata": output([str(profdata),"--version"]),
        "base_flags": flags, "args": vars(a),
        "note": "Local build and training only; no official capacity claim",
    }, indent=2, default=str) + "\n")
    # Identical source, release profile and target CPU across all three builds.
    base = build(out / "baseline",host,flags,env)
    instrumented = build(out / "instrumented",host,
                         flags + ["-C", f"profile-generate={raw}"],env)
    common = [sys.executable, str(BENCH), "--bot", str(bot), "--port", str(a.port)]
    if a.workers is not None:
        common += ["--workers",str(a.workers)]
    if a.server_cpus:
        common += ["--server-cpus",a.server_cpus]
    if a.bot_cpus:
        common += ["--bot-cpus",a.bot_cpus]
    for field in ("senders","bot_threads","pin_fan","pin_io","pin_send","pin_sim","pin_fish"):
        val = getattr(a,field)
        if val is not None:
            common += ["--"+field.replace("_","-"),str(val)]
    run(common + ["--server",str(instrumented),"--profile-dir",str(raw),
                  "--profiles",a.runtime_profile,"--count",str(a.train_count),
                  "--secs",str(a.train_secs),"--seeds",
                  *map(str,a.train_seeds),"--out",str(out/"training")],env)
    profiles = sorted(raw.glob("*.profraw"))
    if not profiles or any(f.stat().st_size == 0 for f in profiles):
        raise RuntimeError("missing or empty LLVM raw profiles")
    run([str(profdata),"merge","-o",str(merged),*map(str,profiles)],env)
    run([str(profdata),"show",str(merged)],env)
    optimized = build(out / "optimized",host,
                      flags + ["-C",f"profile-use={merged}"],env)
    print(f"Baseline: {base}\nPGO:      {optimized}\nProfile:  {merged}",flush=True)
    if not a.skip_eval:
        run(common + ["--server",str(optimized),"--baseline-server",str(base),
                      "--profiles",a.runtime_profile,"baseline","--baseline-profile",a.runtime_profile,
                      "--count",str(a.eval_count),
                      "--secs",str(a.eval_secs),"--seeds",*map(str,a.eval_seeds),
                      "--out",str(out/"evaluation")],env)
    return 0

if __name__ == "__main__":
    sys.exit(main())
