# Probing the binary on this host (NixOS), learned in the TSK-045 review

- `/bin/bash` and `/usr/bin` do not exist: probe scripts start with `#!/usr/bin/env bash`, and an `env -i` run needs
  `PATH=/run/current-system/sw/bin:$(dirname $(command -v git))`.
- A two-file harness is enough for unapply/apply probes: `setup.sh <dir>` makes `<dir>/home`, `<dir>/proj` and a
  git library at `<dir>/lib` (`local/templates/<t>/template.toml`, `local/fragments/...`, committed), and
  `ctxm.sh <dir> <args>` runs `env -i HOME=<dir>/home XDG_CONFIG_HOME=<dir>/home/config CTXM_LIBRARY=<dir>/lib
  target/debug/ctxm -C <dir>/proj <args>`. Answer questions with `echo y |`.
- `ctxm update` takes no template name (the project's template); `ctxm update t` is a usage error.
- Hostile `folders = [...]` in the lock: edit with `sed -i 's|^folders = .*|folders = [...]|'` on an applied project;
  a symlink to an outside empty folder and a user's empty folder are the two cases worth checking (the first must
  stay, the second is removed by design: only empty folders go).
