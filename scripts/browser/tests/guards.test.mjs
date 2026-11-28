// The abuse cases of the browser check's boundary, sent to its guards without a browser (node --test; run by
// scripts/browser-check.sh before any driver). Each test names the break it catches.

import assert from "node:assert/strict";
import { test } from "node:test";
import {
  processesOfBrowser,
  Refusal,
  refuseBrowserNotTheFlakes,
  refuseListeningBrowser,
  refuseProfileOutsideCache,
  refuseProgramByName,
  refuseSetprivNotTheFlakes,
  refuseTemporaryNotTheBrowsers,
} from "../lib/guards.mjs";
import { tcpListenersIn, unixListenersIn } from "../lib/listeners.mjs";

const TCP_HEADER = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n";
/** @param {string} local @param {string} state @param {number} inode */
const tcpRow = (local, state, inode) =>
  `   0: ${local} 00000000:0000 ${state} 00000000:00000000 00:00000000 00000000  1000 0 ${inode} 1 0 100 0\n`;
const UNIX_HEADER = "Num       RefCount Protocol Flags    Type St Inode Path\n";
/** @param {string} flags @param {number} inode @param {string} path */
const unixRow = (flags, inode, path) => `0000000000000000: 00000002 00000000 ${flags} 0001 01 ${inode} ${path}\n`;
const LISTENING = "00010000";
const CONNECTED = "00000000";
const ALL_ADDRESSES_V6 = "00000000000000000000000000000000";
const TEMPORARY = "/tmp/ctxm-browser-Ab12Cd";
const SINGLETON = `${TEMPORARY}/org.chromium.Chromium.x1/SingletonSocket`;
// The socket every real browser holds in its own temporary folder: a reading without it saw no browser.
const OWN = unixListenersIn(UNIX_HEADER + unixRow(LISTENING, 80, SINGLETON));
/** @param {unknown} error */
const refusedAsReachable = (error) =>
  error instanceof Refusal && error.message.includes("outside its temporary folder");

// catches: a browser started with a debugging port again (or any TCP listener) is driven as if it had none.
test("a browser that holds a listening TCP socket is refused, on loopback too", () => {
  const table = TCP_HEADER + tcpRow("0100007F:91C1", "0A", 71) + tcpRow(`${ALL_ADDRESSES_V6}:91C2`, "0A", 72);
  const listeners = tcpListenersIn(table);
  assert.deepEqual(listeners, [
    { kind: "tcp", where: "127.0.0.1:37313", inode: "71" },
    { kind: "tcp", where: "0000:0000:0000:0000:0000:0000:0000:0000:37314", inode: "72" },
  ]);
  for (const listener of listeners) {
    assert.throws(() => refuseListeningBrowser([listener, ...OWN], TEMPORARY), refusedAsReachable, listener.where);
  }
});

// catches: the check goes on when it could not see the browser's sockets at all (a reader that finds nothing).
test("a reading without the browser's own socket is refused, as it could not see the browser", () => {
  assert.throws(() => refuseListeningBrowser([], TEMPORARY), Refusal);
  const connected = unixListenersIn(UNIX_HEADER + unixRow(CONNECTED, 81, SINGLETON));
  assert.throws(() => refuseListeningBrowser(connected, TEMPORARY), Refusal);
});

// catches: a connected socket is read as a listener, so the browser's own connections to `ctxm serve` refuse the start.
test("a TCP or unix socket that only is connected is no listener", () => {
  assert.deepEqual(tcpListenersIn(TCP_HEADER + tcpRow("0100007F:91C1", "01", 71)), []);
  assert.deepEqual(unixListenersIn(UNIX_HEADER + unixRow(CONNECTED, 81, SINGLETON) + unixRow(CONNECTED, 82, "")), []);
});

// catches: a socket any process of the host can connect to (no path, a name outside the file system, a path outside
// the browser's own folder) passes as the browser's private one.
test("a browser that listens on a unix socket outside its temporary folder is refused", () => {
  const table =
    UNIX_HEADER +
    unixRow(LISTENING, 81, "@chromium-devtools") +
    unixRow(LISTENING, 82, "") +
    unixRow(LISTENING, 83, "/tmp/ctxm-browser-Ab12Cd-other/SingletonSocket") +
    unixRow(LISTENING, 84, `${TEMPORARY}/../shared/socket`) +
    unixRow(LISTENING, 85, "/run/user/1000/bus");
  const listeners = unixListenersIn(table);
  assert.equal(listeners.length, 5);
  for (const listener of listeners) {
    assert.throws(() => refuseListeningBrowser([listener, ...OWN], TEMPORARY), refusedAsReachable, listener.where);
  }
});

// catches: the guard refuses the socket every browser makes in its own temporary folder, so the check never runs.
test("a browser that listens only on a socket inside its temporary folder is accepted", () => {
  refuseListeningBrowser(OWN, TEMPORARY);
  refuseListeningBrowser(unixListenersIn(UNIX_HEADER + unixRow(LISTENING, 81, `${TEMPORARY}/a b/socket`)), TEMPORARY);
});

// catches: a setpriv of the host's (by name, outside the store, another package's, the full util-linux's) starts the
// check's children.
test("a setpriv that is not the flake's is refused", () => {
  const hash = "rfdvhfbdhrr2ijcm9vnbydbbw329wswq";
  refuseSetprivNotTheFlakes(`/nix/store/${hash}-util-linux-minimal-2.42.3-bin/bin/setpriv`);
  for (const path of [
    undefined,
    "",
    "setpriv",
    "/usr/bin/setpriv",
    `/nix/store/${hash}-util-linux-2.42.3-bin/bin/setpriv`,
    `/nix/store/${hash}-util-linux-minimal-2.42.3-bin/bin/script`,
    `/nix/store/${hash}-util-linux-minimal-2.42.3-bin/bin/../../../../usr/bin/setpriv`,
    `/nix/store/${hash}-util-linux-minimal-2.42.3-bin/../${hash}-bash-5.2/bin/setpriv`,
    `/nix/store/${hash}-util-linux-minimal-2.42.3-bin/bin/setpriv\n`,
    `/nix/store/short-util-linux-minimal-2.42.3-bin/bin/setpriv`,
  ]) {
    assert.throws(() => refuseSetprivNotTheFlakes(path), Refusal, String(path));
  }
});

// catches: a child named without its path (`chromium`, `ctxm`) is looked up on PATH by setpriv, where the host's is.
test("a child's program named without its whole path is refused", () => {
  refuseProgramByName("/nix/store/d7gmjb7cxfhkrjzml53ncja1li0amhc2-chromium-155.0.8059.39/bin/chromium");
  for (const program of [undefined, "", "chromium", "google-chrome", "./ctxm", "target/debug/ctxm"]) {
    assert.throws(() => refuseProgramByName(program), Refusal, String(program));
  }
});

// catches: the profile lands in the host's own browser folders, or outside .cache/ through `..`.
test("a profile folder outside the cache folder is refused", () => {
  refuseProfileOutsideCache("/repo/.cache", "/repo/.cache/browser-check/run-a/merge/profile");
  for (const profile of [
    "/home/user/.config/chromium",
    "/repo/.cache",
    "/repo/.cache/../profile",
    "/repo/.cache-other/profile",
    "/repo/.cache/browser-check/../../../home/user/.config/google-chrome",
  ]) {
    assert.throws(() => refuseProfileOutsideCache("/repo/.cache", profile), Refusal, profile);
  }
});

// catches: a browser of the host's (google-chrome on PATH, a path outside the store) is started.
test("a browser that is not in the Nix store is refused", () => {
  refuseBrowserNotTheFlakes("/nix/store/d7gmjb7cxfhkrjzml53ncja1li0amhc2-chromium-155.0.8059.39/bin/chromium");
  for (const path of [undefined, "", "google-chrome", "/usr/bin/google-chrome", "/nix/store/../../usr/bin/chromium"]) {
    assert.throws(() => refuseBrowserNotTheFlakes(path), Refusal, String(path));
  }
});

// catches: a stop signals a process of another run, or one that only mentions this run's profile.
test("only processes started for this run's browser are stopped", () => {
  const profile = "/repo/.cache/browser-check/run-a/merge/profile";
  const home = "/repo/.cache/browser-check/run-a/merge/browser-home";
  const processes = [
    { pid: 10, args: ["chromium", `--user-data-dir=${profile}`, "about:blank"] },
    { pid: 11, args: [`chromium --type=renderer --user-data-dir=${profile} --lang=en-US`] },
    { pid: 12, args: [`chromium --type=zygote --user-data-dir=${profile}`] },
    { pid: 22, args: [`chromium --type=renderer --user-data-dir=${profile}-2 --lang=en-US`] },
    { pid: 20, args: ["chromium", "--user-data-dir=/repo/.cache/browser-check/run-b/merge/profile"] },
    { pid: 21, args: ["chromium", `--user-data-dir=${profile}-2`] },
    {
      pid: 13,
      args: ["chrome_crashpad_handler", "--monitor-self", `--database=${home}/.config/chromium/Crash Reports`],
    },
    {
      pid: 23,
      args: ["chrome_crashpad_handler", "--database=/repo/.cache/browser-check/run-a/merge/browser-home-2/x"],
    },
    { pid: 24, args: ["chrome_crashpad_handler", "--database=/home/user/.config/chromium/Crash Reports"] },
    { pid: 30, args: ["grep", "-r", profile, home] },
    { pid: 31, args: ["google-chrome"] },
  ];
  assert.deepEqual(processesOfBrowser(processes, { profile, home }), [10, 11, 12, 13]);
});

// catches: any program in the store, such as a host's own google-chrome or a shell, is started as the browser.
test("a program in the store that is not the flake's Chromium is refused", () => {
  const hash = "d7gmjb7cxfhkrjzml53ncja1li0amhc2";
  for (const path of [
    `/nix/store/${hash}-google-chrome-130.0.6723.58/bin/google-chrome-stable`,
    `/nix/store/${hash}-bash-interactive-5.2/bin/bash`,
    `/nix/store/${hash}-chromium-155.0.8059.39/bin/chromium-browser`,
    `/nix/store/${hash}-chromium-155.0.8059.39/bin/../../${hash}-bash-5.2/bin/bash`,
    `/nix/store/${hash}-chromium-155.0.8059.39/bin/chromium\n`,
  ]) {
    assert.throws(() => refuseBrowserNotTheFlakes(path), Refusal, path);
  }
});

// catches: a stop kills a shell or a search of this user's whose command line only mentions the run's profile switch.
test("a process of another program that names this run's profile switch is not stopped", () => {
  const profile = "/repo/.cache/browser-check/run-a/merge/profile";
  const home = "/repo/.cache/browser-check/run-a/merge/browser-home";
  const processes = [
    { pid: 10, args: [`/nix/store/x-chromium-unwrapped-1/libexec/chromium/chromium --user-data-dir=${profile} --x`] },
    { pid: 30, args: ["bash", "-c", `sleep 100 --user-data-dir=${profile} `] },
    { pid: 31, args: ["pgrep", "-f", `--user-data-dir=${profile}`] },
    { pid: 32, args: ["/usr/bin/env", "chromium", `--user-data-dir=${profile}`] },
    { pid: 33, args: ["sleep", `--database=${home}/x`] },
  ];
  assert.deepEqual(processesOfBrowser(processes, { profile, home }), [10]);
});

// catches: the kill check removes whatever folder its holder names (the home, /tmp itself, a path through `..`) as if
// it were the browser's temporary folder.
test("a temporary folder to remove that is not of the browser's form is refused", () => {
  refuseTemporaryNotTheBrowsers("/tmp/ctxm-browser-Ab12Cd");
  const otherNames = [undefined, "", "/tmp", "/home/user", "/tmp/ctxm-browser-", "/tmp/ctxm-browser-Ab12C"];
  const elsewhere = ["/var/tmp/ctxm-browser-Ab12Cd", "/tmp/../home/ctxm-browser-Ab12Cd", "/tmp/ctxm-browser-Ab12Cd\n"];
  const inside = ["/tmp/ctxm-browser-Ab12Cd/..", "/tmp/ctxm-browser-Ab12Cd/sub"];
  for (const path of [...otherNames, ...elsewhere, ...inside]) {
    assert.throws(() => refuseTemporaryNotTheBrowsers(path), Refusal, String(path));
  }
});
