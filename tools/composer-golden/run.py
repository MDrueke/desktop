#!/usr/bin/env python3
"""Writes each case in cases/ with both message editors, WebKit's page and the native one,
in a debug build of the app on sample data, each run in a private headless sway, and keeps
the HTML each editor hands the composer (what is sent). compare.js then shows whether a
recipient would see the same.

The run is a user's: keys go in with wtype, clicks with vptr, pastes from the clipboard
(wl-copy). The app only lends two debug-build hooks: NIMBRA_GOLDEN_LOAD (a new message
starts with this HTML, as a draft reopened) and NIMBRA_GOLDEN_DUMP (where the composer's
HTML is written).

    cargo build --bin nimbra
    cargo build --release --manifest-path tools/composer-golden/vptr/Cargo.toml
    tools/composer-golden/run.py [-j 4] [case ...]
    node tools/composer-golden/compare.js

A case is a file of steps, one per line (# starts a comment):
    load FILE            the message starts with FILE's HTML (cases/html/), before any step
    type TEXT            typed as it stands, spaces included
    key SPEC...          keys: Return, BackSpace, ctrl+b, ctrl+shift+Left*3 ...
    click BUTTON         a toolbar button: bold italic underline strike link ul ol outdent
                         indent quote clear undo redo
    font NAME            sans serif fixed wide narrow
    size NAME            small normal large huge
    align NAME           left center right
    color HEX            a text colour of the toolbar's palette (ff0000)
    highlight HEX        a background colour of the palette
    paste FILE           FILE (cases/html/) on the clipboard as text/html, then ctrl+v
    wait SECONDS
Every edit case is also reopened: what WebKit wrote is loaded into both editors again
(reopen-NAME), as a draft written before the native editor was chosen.
"""

import argparse
import concurrent.futures
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
SIZE = (1280, 860)
# A new message in the main window, at this size: its body, and the toolbar's buttons.
BODY = (650, 325)
BAR_Y = 278
BAR = dict(font=314, size=350, bold=395, italic=425, underline=455, strike=485, color=518,
           link=564, align=608, ul=643, ol=673, outdent=703, indent=733, quote=763,
           clear=804, undo=845, redo=875)
# editor.html's palette, row by row (eight a row), as both editors lay it out.
COLORS = ['000000', '444444', '666666', '999999', 'cccccc', 'eeeeee', 'f3f3f3', 'ffffff',
          'ff0000', 'ff9900', 'ffff00', '00ff00', '00ffff', '0000ff', '9900ff', 'ff00ff',
          'f4cccc', 'fce5cd', 'fff2cc', 'd9ead3', 'd0e0e3', 'cfe2f3', 'd9d2e9', 'ead1dc',
          'ea9999', 'f9cb9c', 'ffe599', 'b6d7a8', 'a2c4c9', '9fc5e8', 'b4a7d6', 'd5a6bd',
          'e06666', 'f6b26b', 'ffd966', '93c47d', '76a5af', '6fa8dc', '8e7cc3', 'c27ba0',
          'cc0000', 'e69138', 'f1c232', '6aa84f', '45818e', '3d85c6', '674ea7', 'a64d79',
          '990000', 'b45f06', 'bf9000', '38761d', '134f5c', '0b5394', '351c75', '741b47',
          '660000', '783f04', '7f6000', '274e13', '0c343d', '073763', '20124d', '4c1130']
# The menus each editor draws itself, where they open at this size.
MENU = {
    'native': dict(
        font=dict(sans=(370, 323), serif=(370, 354), fixed=(370, 383), wide=(370, 414), narrow=(370, 443)),
        size=dict(small=(390, 323), normal=(390, 353), large=(390, 383), huge=(390, 414)),
        align=dict(left=(660, 323), center=(660, 353), right=(660, 383)),
        grid=dict(back=(525, 336), text=(689, 336), dx=19.3, rows=[0, 19, 38, 57, 76, 95, 114, 133])),
    'wpe': dict(
        font=dict(sans=(370, 327), serif=(370, 360), fixed=(370, 391), wide=(370, 425), narrow=(370, 458)),
        size=dict(small=(400, 324), normal=(400, 355), large=(400, 389), huge=(400, 434)),
        align=dict(left=(618, 323), center=(618, 351), right=(618, 380)),
        grid=dict(back=(527, 346), text=(685, 346), dx=18, rows=[0, 22, 45, 63, 81, 99, 117, 135])),
}
EDITORS = ['wpe', 'native']


class Case:
    def __init__(self, name, steps, load=None):
        self.name, self.steps, self.load = name, steps, load

    @staticmethod
    def read(path):
        steps, load = [], None
        for line in path.read_text().splitlines():
            if not line.strip() or line.lstrip().startswith('#'):
                continue
            verb, _, rest = line.partition(' ')
            if verb == 'load':
                load = HERE / 'cases' / 'html' / rest.strip()
            else:
                steps.append((verb, rest))
        return Case(path.stem, steps, load)


class Session:
    """A private sway with the app in it, on sample data."""

    def __init__(self, args, editor, load):
        self.args, self.editor = args, editor
        # Short: sway's socket path must fit in sun_path.
        self.root = Path(tempfile.mkdtemp(prefix='cg-'))
        for d in ('config', 'data', 'cache', 'run'):
            (self.root / d).mkdir()
        (self.root / 'run').chmod(0o700)
        (self.root / 'sway.conf').write_text(f'output HEADLESS-1 resolution {SIZE[0]}x{SIZE[1]}\n')
        env = {k: v for k, v in os.environ.items()
               if k not in ('WAYLAND_DISPLAY', 'DISPLAY', 'DBUS_SESSION_BUS_ADDRESS')}
        env.update(XDG_RUNTIME_DIR=str(self.root / 'run'), WLR_BACKENDS='headless',
                   WLR_RENDERER='pixman', WLR_LIBINPUT_NO_DEVICES='1',
                   XDG_CONFIG_HOME=str(self.root / 'config'), XDG_DATA_HOME=str(self.root / 'data'),
                   XDG_CACHE_HOME=str(self.root / 'cache'), HOME=str(self.root))
        log = open(self.root / 'sway.log', 'w')
        self.sway = subprocess.Popen(['sway', '-c', str(self.root / 'sway.conf')], env=env,
                                     stdout=log, stderr=log)
        for _ in range(100):
            sockets = [p for p in (self.root / 'run').glob('wayland-*') if not p.name.endswith('.lock')]
            if sockets:
                break
            time.sleep(0.1)
        else:
            raise RuntimeError('sway did not start')
        env['WAYLAND_DISPLAY'] = sockets[0].name
        # No session bus: the app must not reach the user's keyring or portals.
        env['DBUS_SESSION_BUS_ADDRESS'] = f'unix:path={self.root}/run/no-bus'
        self.env = env
        # A keyboard that stays: sway has none of its own, and when the last wtype keyboard
        # goes, the window loses the keyboard focus. The app then counts as in the
        # background, and WebKit's page closes its bars (the link bar) as it does then.
        self.held = subprocess.Popen(['wtype', '-s', '2000000000'], env=env)
        self.dump = self.root / 'dump.html'
        app_env = dict(env, NIMBRA_DEMO='1', NIMBRA_EDITOR=editor, NIMBRA_GOLDEN_DUMP=str(self.dump))
        if load:
            app_env['NIMBRA_GOLDEN_LOAD'] = str(load)
        # The bundled WebKit (scripts/wpe-fetch.sh), as for `cargo run`.
        wpe = os.environ.get('NIMBRA_WPE_DIR')
        if wpe:
            app_env['LD_LIBRARY_PATH'] = ':'.join(
                filter(None, [f'{wpe}/lib', os.environ.get('LD_LIBRARY_PATH')]))
        app_log = open(self.root / 'nimbra.log', 'w')
        self.app = subprocess.Popen([args.binary], env=app_env, stdout=app_log, stderr=app_log)
        self.vptr = subprocess.Popen([args.vptr, str(SIZE[0]), str(SIZE[1]), '-'], env=env,
                                     stdin=subprocess.PIPE, text=True,
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def close(self):
        for p in (self.vptr, self.held, self.app, self.sway):
            p.kill()
            p.wait()
        if not self.args.keep:
            shutil.rmtree(self.root, ignore_errors=True)

    def wtype(self, *args):
        # The first key of every wtype call is lost in a headless sway: a Shift goes first.
        subprocess.run(['wtype', '-k', 'Shift_L', '-s', '400', *args], env=self.env, check=True)
        time.sleep(self.args.pace)
        self.settle()

    def settle(self, quiet=0.8, longest=30):
        """Waits until the editor has handed over nothing new for `quiet` seconds. Each
        wtype call brings a keyboard (and keymap) of its own: one that arrives while the app
        still works through the keys before it (a debug build, a long text) is lost."""
        start = time.monotonic()
        while time.monotonic() - start < longest:
            try:
                age = time.time() - self.dump.stat().st_mtime
            except FileNotFoundError:
                age = quiet
            if age >= quiet:
                return
            time.sleep(quiet - age + 0.05)

    def click(self, x, y):
        self.vptr.stdin.write(f'move {round(x)} {round(y)}\nsleep 150\nclick\n')
        self.vptr.stdin.flush()
        time.sleep(self.args.pace + 0.3)
        self.settle()

    def keys(self, specs):
        args = []
        for spec in specs.split():
            spec, _, times = spec.partition('*')
            *mods, key = spec.split('+')
            for _ in range(int(times or 1)):
                for m in mods:
                    args += ['-M', m]
                args += ['-k', key]
                for m in reversed(mods):
                    args += ['-m', m]
                args += ['-s', '60']
        self.wtype(*args)

    def menu(self, button, x, y):
        self.click(BAR[button], BAR_Y)
        self.click(x, y)

    def swatch(self, which, hex):
        grid = MENU[self.editor]['grid']
        i = COLORS.index(hex.lower().lstrip('#'))
        x0, y0 = grid[which]
        self.menu('color', x0 + (i % 8) * grid['dx'], y0 + grid['rows'][i // 8])

    def step(self, verb, rest):
        if verb == 'type':
            self.wtype(rest)
        elif verb == 'key':
            self.keys(rest)
        elif verb == 'click':
            self.click(BAR[rest.strip()], BAR_Y)
        elif verb in ('font', 'size', 'align'):
            self.menu(verb, *MENU[self.editor][verb][rest.strip()])
        elif verb == 'color':
            self.swatch('text', rest.strip())
        elif verb == 'highlight':
            self.swatch('back', rest.strip())
        elif verb == 'paste':
            html = (HERE / 'cases' / 'html' / rest.strip()).read_bytes()
            subprocess.run(['wl-copy', '-t', 'text/html'], input=html, env=self.env, check=True)
            time.sleep(0.5)
            self.keys('ctrl+v')
        elif verb == 'wait':
            time.sleep(float(rest))
        else:
            raise ValueError(f'unknown step {verb!r}')


def run(args, case, editor):
    raw = args.out / 'raw'
    session = Session(args, editor, case.load)
    try:
        time.sleep(args.startup)
        session.keys('c')
        time.sleep(2.5)
        session.click(*BODY)
        for verb, rest in case.steps:
            session.step(verb, rest)
        time.sleep(2)
        subprocess.run(['grim', str(args.out / 'shots' / f'{case.name}.{editor}.png')],
                       env=session.env, check=False)
        out = raw / f'{case.name}.{editor}.html'
        if session.dump.exists():
            shutil.copy(session.dump, out)
        else:
            out.write_text('')
            print(f'{case.name} ({editor}): the editor gave no HTML', file=sys.stderr)
    finally:
        session.close()
    return f'{case.name} ({editor})'


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('cases', nargs='*', help='case names (default: all)')
    ap.add_argument('-j', '--jobs', type=int, default=3)
    ap.add_argument('--binary', default=str(REPO / 'target' / 'debug' / 'nimbra'))
    ap.add_argument('--vptr', default=str(HERE / 'vptr' / 'target' / 'release' / 'vptr'))
    ap.add_argument('--out', type=Path, default=HERE / 'out')
    ap.add_argument('--startup', type=float, default=16, help='seconds the app takes to start')
    ap.add_argument('--pace', type=float, default=0.5, help='seconds after each step')
    ap.add_argument('--keep', action='store_true', help='keep each run\'s folder (logs)')
    ap.add_argument('--no-reopen', action='store_true')
    args = ap.parse_args()
    for d in ('raw', 'shots'):
        (args.out / d).mkdir(parents=True, exist_ok=True)
    cases = [Case.read(p) for p in sorted((HERE / 'cases').glob('*.case'))]
    if args.cases:
        cases = [c for c in cases if c.name in args.cases]
    jobs = [(c, e) for c in cases for e in EDITORS]

    def go(jobs):
        with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
            for done in pool.map(lambda j: run(args, j[0], j[1]), jobs):
                print(done, flush=True)

    go(jobs)
    if not args.no_reopen:
        again = [Case(f'reopen-{c.name}', [], args.out / 'raw' / f'{c.name}.wpe.html')
                 for c in cases if c.load is None and not any(v == 'paste' for v, _ in c.steps)]
        again = [c for c in again if c.load.exists()
                 and re.sub(r'<[^>]*>|&nbsp;|\s', '', c.load.read_text())]
        go([(c, e) for c in again for e in EDITORS])


if __name__ == '__main__':
    main()
