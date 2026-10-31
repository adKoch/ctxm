import { mount } from "svelte";
import App from "./App.svelte";
import { ApiClient } from "./lib/api/client";
import { readStyleNonce, readToken } from "./lib/session";
import "./lib/ui/fonts/fonts.css";
import "./app.css";

const token = readToken({ location: window.location, storage: window.sessionStorage, history: window.history });
const api = token === null ? null : new ApiClient({ token, origin: window.location.origin });
const target = document.getElementById("app");

if (target !== null) {
  mount(App, { target, props: { api, nonce: readStyleNonce(document) } });
}
