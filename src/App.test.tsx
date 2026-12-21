// @vitest-environment jsdom
import { it, expect, vi } from "vitest";
import { render, fireEvent, screen } from "@testing-library/react";
import { App } from "./App";
import { invoke } from "@tauri-apps/api/core";
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(), Channel: class {} }));
it("persists onboarding and reviews a chosen snapshot through IPC", async () => {
	localStorage.clear();
	render(<App />);
	const click = (name: string) => fireEvent.click(screen.getByText(name));
	click("English");
	click("Dark");
	click("Continue");
	expect(localStorage.ready).toBe("1");
	expect(document.documentElement.dataset.theme).toBe("dark");
	click("Add your project here");
	const r = {
		files: 1,
		parsed: 1,
		project: "abc",
		status: "ready",
		invalid: 0,
		skipped: 0,
		findings: [],
	};
	vi.mocked(invoke)
		.mockResolvedValueOnce(r)
		.mockResolvedValueOnce({ ...r, status: "completed" });
	click("Folder");
	await screen.findByText(/#abc/);
	click("Start audit");
	await screen.findByText("Open report");
	click("Open report");
	expect(await screen.findByText(/Names and code hidden/)).toBeTruthy();
	click("Back");
	vi.mocked(invoke).mockResolvedValueOnce([]);
	click("History");
	await screen.findByText("No saved reports");
	click("Settings");
	click("Русский");
	expect(screen.getByText("Оформление")).toBeTruthy();
});
