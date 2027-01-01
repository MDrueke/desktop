"""Plays the flows of a test binary in several processes (one app at a time in each), then
compares their pictures with the approved ones and writes the page. See scripts/flows.sh.

    flows.py play <test binary> <folder> [part of a name]
    flows.py approve <folder>

In the folder: `approved/<flow>/<accounts>/<look>/NN.png` and `run/...` are the pictures,
`approved/known/<flow>.<accounts>.json` what each approved one was drawn from (`scenes`),
and `run/reports` what the processes say they played."""

import functools
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

# About what a launch, a step and a picture take, in ms: for a fair share each.
PLAY, ACT, DRAW, SHARE = 30, 2.5, 1, 180


@functools.cache
def renderer():
    """What makes the pixels: GPUI and its patch, and the system."""
    made = hashlib.sha256(platform.platform().encode())
    made.update(Path("patches/gpui.patch").read_bytes())
    return made.hexdigest()[:16]


def nosync(out):
    """`flows-nosync.c` built, or None without a C compiler: slower, and otherwise the same."""
    source, made = Path("scripts/flows-nosync.c"), out / "nosync.lib"
    if not made.exists() or made.stat().st_mtime < source.stat().st_mtime:
        try:
            built = subprocess.run(["cc", "-O1", "-shared", "-fPIC", "-o", made, source])
        except OSError:
            return None
        if built.returncode:
            return None
    return made


def fresh(folder):
    if folder.exists():
        shutil.rmtree(folder)
    folder.mkdir(parents=True)


def read_known(approved):
    return {
        file.stem.replace(".", "/"): json.loads(file.read_text())
        for file in sorted((approved / "known").glob("*.json"))
    }


def write_known(approved, flow, was):
    folder = approved / "known"
    folder.mkdir(parents=True, exist_ok=True)
    file = folder / f"{flow.replace('/', '.')}.json"
    # In one go: a run that is stopped leaves the file it had.
    made = file.with_suffix(".new")
    made.write_text(json.dumps(was))
    made.replace(file)


def find_twins(known):
    """Marks each picture that is another's twin: drawn from the very same in every look. In
    a run, it is enough to draw it in one look and find it the same there: its twin is drawn
    in all of them."""
    first = {}
    for flow, was in known.items():
        looks = [was["looks"][look] for look in sorted(was["looks"])]
        twins = []
        for n in range(min((len(look["scenes"]) for look in looks), default=0)):
            scenes = tuple(look["scenes"][n] for look in looks)
            if len(looks) < 2 or not all(scenes):
                twins.append(None)
                continue
            key = (tuple(sorted(was["looks"])), scenes)
            twin = first.setdefault(key, [flow, n])
            twins.append(None if twin == [flow, n] else twin)
        was["twins"] = twins


def plan(known, twins):
    """How many looks each playing of a flow is drawn in, and how long that takes."""
    shares = {}
    for flow, was in known.items():
        looks = len(was["looks"])
        pictures = len(was["twins"])
        drawn = sum(twin is None for twin in was["twins"]) if twins else pictures
        parts = min(looks, max(1, round(drawn * looks * DRAW / SHARE)))
        at_once = -(-looks // parts)
        shares[flow] = {"looks": at_once, "ms": int(PLAY + pictures * ACT + drawn * at_once * DRAW)}
    return shares


@functools.cache
def text_file(out):
    """What the system's text is made of: its letters and lines, kept by the runs."""
    made = hashlib.sha256(renderer().encode())
    # Not its folder `view`: those are for the cards in assistants (`mcp/views.rs`).
    for font in sorted(f for f in Path("assets/fonts").iterdir() if f.is_file()):
        made.update(font.read_bytes())
    return out / "text" / made.hexdigest()[:16]


def keep_text(out):
    """Adds what the processes made to the file, once each."""
    file = text_file(out)
    new = sorted(file.parent.glob(f"{file.name}.*.new"))
    if not new:
        return
    entries = {}
    for part in [file, *new]:
        data = part.read_bytes() if part.exists() else b""
        at = 0
        while at + 20 <= len(data):
            end = at + 20 + int.from_bytes(data[at + 16 : at + 20], "little")
            entries.setdefault(data[at : at + 16], data[at:end])
            at = end
    made = file.with_suffix(".making")
    made.write_bytes(b"".join(entries.values()))
    made.replace(file)
    for part in new:
        part.unlink()


def play(binary, out, only, shares, these=None, twins=True):
    """Plays the flows, and gives what the processes that failed said, and the flows that
    stopped before their end (a report of theirs is missing)."""
    claims = out / "claims"
    fresh(claims)
    (out / "plan.json").write_text(
        json.dumps({"flows": shares, "these": these, "twins": twins})
    )
    env = {
        **os.environ,
        "NIMBRA_FLOWS_DIR": str(out),
        "NIMBRA_FLOWS_ONLY": only,
        "NIMBRA_FLOWS_RENDERER": renderer(),
    }
    if "FLOWS_WHOLE" not in os.environ:
        text_file(out).parent.mkdir(exist_ok=True)
        env["NIMBRA_FLOWS_TEXT"] = str(text_file(out))
    library = nosync(out)
    if library:
        env["DYLD_INSERT_LIBRARIES" if sys.platform == "darwin" else "LD_PRELOAD"] = str(library)
    workers = [
        subprocess.Popen(
            [binary, "--exact", "--test-threads=1", "app::flow_tests::play"],
            env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
            # Python then starts it the quick way (posix_spawn).
            close_fds=False,
        )
        for _ in range(int(os.environ.get("FLOWS_JOBS", os.cpu_count() or 4)))
    ]
    said = [worker.communicate()[0] for worker in workers]
    keep_text(out)
    # Each claim says which report it is to make.
    stopped = [
        claim.read_text() for claim in claims.iterdir()
        if not (out / "run/reports" / f"{claim.read_text()}.json").exists()
    ]
    return [text for text, worker in zip(said, workers) if worker.returncode], stopped


def read_reports(out):
    return [json.loads(file.read_text()) for file in sorted((out / "run/reports").iterdir())]


def moved(reports, known, stopped):
    """The pictures that are no longer what they were approved as, in a look."""
    gone = {
        (flow, n)
        for flow, was in known.items()
        if any(name.startswith(flow.replace("/", ".") + ".") for name in stopped)
        for n in range(len(was["twins"]))
    }
    for report in reports:
        was = known.get(report["flow"])
        if not was or not was["twins"]:
            continue
        ended = min(len(page["scenes"]) for page in report["pages"])
        gone.update((report["flow"], n) for n in range(ended, len(was["twins"])))
        for page in report["pages"]:
            before = was["looks"].get(page["look"], {"scenes": []})["scenes"]
            for n, (scene, had) in enumerate(zip(page["scenes"], before)):
                if scene not in (had, "twin"):
                    gone.add((report["flow"], n))
    return gone


def forget_unseen(was, seen):
    """What makes the pictures changed since these were approved. Only those seen again, each
    a (look, number), are still known by what they were drawn from: the others are drawn
    again, and compared, the next time they are played."""
    for look, page in was["looks"].items():
        page["scenes"] = [
            scene if (look, n) in seen else "" for n, scene in enumerate(page["scenes"])
        ]


def left_out(reports, known, stopped, only):
    """The approved pictures that a run of `only` should have had, and did not: a step, a flow
    or a language that is no more. Not those of a flow that failed, which is said already."""
    had = {
        (report["flow"], page["look"]): len(page["hashes"]) if report["passed"] else None
        for report in reports for page in report["pages"]
    }
    gone = []
    for flow, was in known.items():
        if any(name.startswith(flow.replace("/", ".") + ".") for name in stopped):
            continue
        for look, page in was["looks"].items():
            count = had.get((flow, look), 0)
            if only in f"{flow}/{look}" and count is not None:
                gone += [f"{flow}/{look}/{n + 1:02}" for n in range(count, len(page["hashes"]))]
    return gone


def approve(out):
    run, approved = out / "run", out / "approved"
    ended = run / "ended.json"
    if not ended.exists():
        sys.exit("flows: no run to approve, or it was stopped before its end: play them again")
    ended = json.loads(ended.read_text())
    if not ended["passed"]:
        sys.exit("flows: not approved: a flow failed in the last run")
    known = read_known(approved)
    for report in read_reports(out):
        was = known.setdefault(report["flow"], {"looks": {}})
        if was.get("renderer") != report["renderer"]:
            forget_unseen(was, set())
        was["renderer"] = report["renderer"]
        for page in report["pages"]:
            old = was["looks"].get(page["look"], {"scenes": [], "hashes": []})
            # A twin was found to be what it was.
            was["looks"][page["look"]] = {
                of: [old[of][n] if it == "twin" else it for n, it in enumerate(page[of])]
                for of in ("hashes", "scenes")
            }
    for picture in run.glob("*/*/*/*.png"):
        to = approved / picture.relative_to(run)
        to.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(picture, to)
    for picture in ended["removed"]:
        (approved / f"{picture}.png").unlink(missing_ok=True)
        flow, look, n = picture.rsplit("/", 2)
        looks = known.get(flow, {"looks": {}})["looks"]
        # A shorter flow's list is this run's already; one not played has its own still.
        if look in looks:
            for of in ("hashes", "scenes"):
                del looks[look][of][int(n) - 1:]
            if not looks[look]["hashes"]:
                del looks[look]
    for flow in [flow for flow, was in known.items() if not was["looks"]]:
        del known[flow]
        (approved / "known" / f"{flow.replace('/', '.')}.json").unlink(missing_ok=True)
    find_twins(known)
    for flow, was in known.items():
        write_known(approved, flow, was)
    print("flows: approved")


def fit(binary, out, only):
    """Says which texts lack the room they need, in every language, with the windows as in the
    pictures and as small as they go."""
    known = read_known(out / "approved")
    said_in_english = {
        line.split("=", 1)[1].strip()
        for file in Path("locales/en-US").glob("*.ftl")
        for line in file.read_text().splitlines() if "=" in line
    }
    means = {
        "cut": "is cut off", "wide": "is wider than its room", "out": "is out of what it is in",
        "tall": "is higher than its room", "over": "is over another text",
        "short": "is shortened", "tooltip": "is a tooltip whose words go out of it",
    }
    failed = 0
    for size in ["usual", "small"]:
        here = out / "fit" / size
        here.mkdir(parents=True, exist_ok=True)
        fresh(here / "run")
        (here / "run/reports").mkdir()
        os.environ["NIMBRA_FLOWS_FIT"] = size
        said, stopped = play(binary, here, only, plan(known, False), twins=False)
        # What English shows too is a mail's, or a word every language has.
        pages = [(r["flow"], page) for r in read_reports(here) for page in r["pages"]]
        english = {
            text["text"] for _, page in pages if page["look"].startswith("en-US")
            for picture in page["texts"] for text in picture
        } - said_in_english
        found, looked_at = defaultdict(list), 0
        for flow, page in pages:
            for n, picture in enumerate(page["texts"]):
                looked_at += len(picture)
                for text in picture:
                    # What is cut is out of its room as well: said once.
                    wrong = text["wrong"]
                    if any(what == "cut" for what, *_ in wrong):
                        wrong = [one for one in wrong if one[0] not in ("wide", "out")]
                    wrong = list(wrong)
                    if text["shown"] is not None and text["text"] not in english:
                        wrong.append(["short", 0, text["shown"]])
                    for what, by, *other in wrong:
                        key = (what, page["look"], text["text"], *other)
                        found[key].append((by, f"{flow}/{n + 1:02}", text["at"]))
        print(f"flows: {looked_at} texts looked at in {size} windows (pictures in {here / 'run'})")
        for (what, look, text, *other), places in sorted(found.items()):
            by, where, at = max(places)
            # A tooltip is looked at wherever it would show.
            at = f" at {at[0]:.0f},{at[1]:.0f}" if at else ""
            by = f" by {by:.0f} px" if by else ""
            other = f" ({other[0]!r})" if other else ""
            print(f"  {look}: {text!r} {means[what]}{by}{other}, in {where}{at}")
        print("\n".join(said + [f"flows: {name} stopped before its end" for name in stopped]))
        failed += len(found) + len(stopped)
    sys.exit(1 if failed else 0)


def main(binary, out, only):
    began = time.monotonic()
    run, approved = out / "run", out / "approved"
    fresh(run)
    (run / "reports").mkdir()
    known = read_known(approved)
    # The whole of it: each flow played in each language from its launch, and all drawn.
    whole = "FLOWS_WHOLE" in os.environ
    twins = not whole and not only
    shares = {flow: {"looks": 1, "ms": 0} for flow in known} if whole else plan(known, twins)
    said, stopped = play(binary, out, only, shares, twins=twins)
    reports = read_reports(out)
    if not reports and not stopped:
        sys.exit(f"flows: none has {only!r} in its name")
    if twins:
        # A picture that changed no longer speaks for its twins: they are drawn too.
        gone = moved(reports, known, stopped)
        alone = sorted(
            flow for flow, was in known.items()
            if any(twin and tuple(twin) in gone for twin in was["twins"])
        )
        if alone:
            for file, report in zip(sorted((run / "reports").iterdir()), reports):
                if report["flow"] in alone:
                    file.unlink()
            again, also = play(binary, out, only, plan(known, False), these=alone, twins=False)
            said += again
            stopped = sorted({*stopped, *also})
            reports = read_reports(out)

    changed, new, steps, pictures, failed, played = [], [], 0, 0, 0, 0
    spent = Counter()
    learned = set()
    # The pictures seen to be the approved ones, by flow.
    seen = defaultdict(set)
    for report in reports:
        flow = report["flow"]
        spent["launch"] += report["steps"][0]["acted_us"]
        spent["act"] += sum(step["acted_us"] for step in report["steps"][1:])
        spent["draw"] += sum(step["drawn_us"] for step in report["steps"])
        for page in report["pages"]:
            played += 1
            failed += not report["passed"]
            steps += len(report["steps"])
            pictures += len(page["hashes"])
            before = known.get(flow, {"looks": {}})["looks"].get(page["look"])
            had = before["hashes"] if before else []
            for n, picture in enumerate(page["hashes"]):
                if picture == "twin":
                    continue
                where = f"{flow}/{page['look']}/{n + 1:02}"
                if n >= len(had):
                    new.append(where)
                    continue
                if had[n] != picture:
                    changed.append(where)
                    continue
                seen[flow].add((page["look"], n))
                if (
                    before["scenes"][n] != page["scenes"][n]
                    or known[flow]["renderer"] != report["renderer"]
                ):
                    # The same picture, drawn from something else or by something else:
                    # known by it from now on.
                    before["scenes"][n] = page["scenes"][n]
                    learned.add(flow)
    for flow in learned:
        if known[flow]["renderer"] != renderer():
            forget_unseen(known[flow], seen[flow])
        known[flow]["renderer"] = renderer()
    if learned:
        find_twins(known)
        for flow, was in known.items():
            write_known(approved, flow, was)
    removed = left_out(reports, known, stopped, only)
    passed = not (said or failed or stopped)
    (run / "ended.json").write_text(json.dumps({"passed": passed, "removed": removed}))
    took = time.monotonic() - began

    raw = ",".join(file.read_text() for file in sorted((run / "reports").iterdir()))
    said_page = {"changed": changed, "new": new, "removed": removed, "seconds": round(took, 1)}
    (out / "run.js").write_text(f"const run = {json.dumps(said_page)}, reports = [{raw}]")
    shutil.copyfile("scripts/flows.html", out / "index.html")
    if said:
        print("\n".join(said))
    plays = max(len(reports), 1)
    for name in stopped:
        print(f"flows: {name} stopped before its end")
    print(
        f"flows: {played} played, {steps} steps and {pictures} pictures in {took:.2f} s "
        f"({plays} launches of {spent['launch'] / plays / 1000:.0f} ms, "
        f"{spent['act'] / 1e6:.1f} s to act, {spent['draw'] / 1e6:.1f} s to draw, by "
        f"{os.environ.get('FLOWS_JOBS', os.cpu_count())} at once), "
        f"{failed + len(stopped)} failed, {len(changed)} pictures changed, {len(new)} new, {len(removed)} removed"
    )
    print(out / "index.html")
    # 2: all passed, and the pictures are not the approved ones.
    sys.exit(1 if not passed else 2 if changed or new or removed else 0)


if sys.argv[1] == "approve":
    approve(Path(sys.argv[2]))
elif sys.argv[1] == "fit":
    fit(sys.argv[2], Path(sys.argv[3]), sys.argv[4] if len(sys.argv) > 4 else "")
else:
    main(sys.argv[2], Path(sys.argv[3]), sys.argv[4] if len(sys.argv) > 4 else "")
