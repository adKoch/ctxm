// The abuse cases of the browser check's boundary, sent to its guards without a browser (node --test; run by
// scripts/browser-check.sh before any driver). Each test names the break it catches.

import assert from "node:assert/strict";
import { test } from "node:test";
import {
  loopbackDevToolsPort,
  processesOfBrowser,
  Refusal,
  refuseBrowserNotTheFlakes,
  refuseListenerBeyondLoopback,
  refuseProfileOutsideCache,
} from "../lib/guards.mjs";
import { listenersIn } from "../lib/listeners.mjs";

const HEADER = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n";
const tcpRow = (local, state) =>
  `   0: ${local} 00000000:0000 ${state} 00000000:00000000 00:00000000 00000000  1000 0 1\n`;
const ALL_ADDRESSES_V6 = "00000000000000000000000000000000";
const LOOPBACK_V6 = "00000000000000000000000001000000";

// catches: a DevTools port open to the network (0.0.0.0 or [::]) is used as if it were loopback only.
test("a DevTools port that also listens on every address is refused", () => {
  const table = HEADER + tcpRow("0100007F:91C1", "0A") + tcpRow("00000000:91C1", "0A");
  assert.deepEqual(listenersIn(table, 0x91c1), ["127.0.0.1", "0.0.0.0"]);
  assert.throws(() => refuseListenerBeyondLoopback(listenersIn(table, 0x91c1)), Refusal);
  assert.throws(
    () => refuseListenerBeyondLoopback(listenersIn(HEADER + tcpRow(`${ALL_ADDRESSES_V6}:91C1`, "0A"), 0x91c1)),
    Refusal,
  );
  assert.throws(() => refuseListenerBeyondLoopback(["192.168.0.27"]), Refusal);
});

// catches: the check goes on when it could not see the listener at all (a port it cannot vouch for).
test("a DevTools port with no listener in the tables is refused", () => {
  const connectedOnly = HEADER + tcpRow("0100007F:91C1", "01") + tcpRow("0100007F:91C2", "0A");
  assert.deepEqual(listenersIn(connectedOnly, 0x91c1), []);
  assert.throws(() => refuseListenerBeyondLoopback([]), Refusal);
});

// catches: the guard refuses the browser's normal loopback listener, so the check never runs.
test("a DevTools port on loopback only is accepted", () => {
  refuseListenerBeyondLoopback(listenersIn(HEADER + tcpRow("0100007F:91C1", "0A"), 0x91c1));
  refuseListenerBeyondLoopback(listenersIn(HEADER + tcpRow(`${LOOPBACK_V6}:91C1`, "0A"), 0x91c1));
});

// catches: a DevTools address on another host, or one that only starts like loopback, is connected to.
test("an announced DevTools address that is not 127.0.0.1 is refused", () => {
  assert.equal(
    loopbackDevToolsPort("ws://127.0.0.1:37313/devtools/browser/38d95ba9-270c-40ff-9249-8266ce5dc963"),
    37313,
  );
  for (const url of [
    "ws://0.0.0.0:37313/devtools/browser/38d95ba9",
    "ws://192.168.0.27:37313/devtools/browser/38d95ba9",
    "ws://127.0.0.1.evil.example:37313/devtools/browser/38d95ba9",
    "ws://127.0.0.1:37313@evil.example/devtools/browser/38d95ba9",
    "wss://127.0.0.1:37313/devtools/browser/38d95ba9",
    "ws://127.0.0.1:0/devtools/browser/38d95ba9",
    "ws://127.0.0.1:99999/devtools/browser/38d95ba9",
  ]) {
    assert.throws(() => loopbackDevToolsPort(url), Refusal, url);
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
