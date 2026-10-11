# Probing commands that ask (ctxm apply)

- The agent's Bash tool leaves stdin open: `ctxm apply` without a redirect waits on the question until the 120 s
  timeout and moves to the background. Always give it input: `printf 'd\nn\n' | ctxm ...`, or `</dev/null` for
  end of input. Stop a stuck run by its PID (`pgrep -af "target/debug/ctxm -C"`, then `kill <pid>`).
- To test "the project changed while the question waited": `( sleep 0.5; echo edited > proj/f; echo y ) | ctxm apply t`.
- Injected write failure that is easy to undo: `chmod 555` on a folder a target goes into (e.g. `.git/hooks`).
- Fragments are rendered only when the entry says so; `{{ x }}` in a plain fragment is copied as is.
