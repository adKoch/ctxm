# A block component inside `<p>` (TSK-059 review)
Svelte cannot see that a child component (ErrorBox renders `<div role="alert">`) lands inside a `<p>`; client-side
mounting builds the DOM directly, so it renders, but the HTML is invalid (a `div` in a `p`). Check where ErrorBox,
Card or DiffLines are placed inside `<p>` in a diff: no check catches it.
