import { afterAll, vi } from "vitest";
import { JSDOM } from "jsdom";

// Load the DOM after Vitest has acknowledged its worker startup.
const dom = new JSDOM("<!doctype html><html><body></body></html>", {
	url: "https://vulnex.invalid/",
	pretendToBeVisual: true,
});
for (const name of [
	"window",
	"document",
	"navigator",
	"HTMLElement",
	"Element",
	"Node",
	"MutationObserver",
	"localStorage",
	"Event",
	"MouseEvent",
	"getComputedStyle",
]) {
	vi.stubGlobal(name, dom.window[name]);
}
afterAll(async () => {
	await new Promise((resolve) => setImmediate(resolve));
	dom.window.close();
});
