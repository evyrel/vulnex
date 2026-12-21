import { it, expect, vi, afterEach } from "vitest";
import { render, fireEvent, screen, cleanup } from "@testing-library/react";
import { App } from "./App";
import { invoke } from "@tauri-apps/api/core";
afterEach(cleanup);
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

it("keeps categories independent and displays partial Cargo scope", async () => {
	localStorage.clear();
	localStorage.lang = "en";
	localStorage.ready = "1";
	vi.mocked(invoke).mockReset();
	render(<App />);
	const click = (label: string) => fireEvent.click(screen.getByText(label));
	const profile = {
		security: false,
		architecture: false,
		quality: false,
		dependencies: true,
	};
	const snapshot = {
		project: "abcd",
		files: 3,
		cargoFiles: 2,
		status: "ready",
		findings: [],
		invalid: 0,
		skipped: 0,
	};
	vi.mocked(invoke)
		.mockResolvedValueOnce(snapshot)
		.mockResolvedValueOnce({
			...snapshot,
			files: 2,
			profile,
			status: "partial",
			parsed: 2,
			cargo: {
				manifests: 1,
				declarations: 1,
				locks: 1,
				checked: 1,
				unsupported: 1,
				matches: [
					{
						id: "RUSTSEC-2024-0421",
						package: "idna",
						version: "0.5.0",
						fixed: "1.0.0",
						modified: "2025-10-28",
					},
				],
			},
		});
	click("Add your project here");
	click("Folder");
	await screen.findByText(/#abcd/);
	for (const name of ["Security", "Architecture", "Quality", "Dependencies"]) {
		click(name);
	}
	expect(
		screen
			.getByRole("button", { name: "Start audit" })
			.hasAttribute("disabled"),
	).toBe(true);
	click("Dependencies");
	click("Start audit");
	await screen.findByText("Open report");
	expect(invoke).toHaveBeenLastCalledWith(
		"job",
		expect.objectContaining({ action: "run", profile }),
	);
	click("Open report");
	expect(await screen.findByText("Partial review")).toBeTruthy();
	fireEvent.click(await screen.findByText(/RUSTSEC-2024-0421/));
	expect(screen.getByText(/Fixed boundary/)).toBeTruthy();
	expect(screen.queryByText(/Max fan-out/)).toBeNull();
});

it("retains unsaved results and retries without submitting a report", async () => {
	localStorage.clear();
	localStorage.ready = "1";
	localStorage.lang = "en";
	const ready = { files: 1, project: "unsaved", status: "ready", findings: [] };
	vi.mocked(invoke)
		.mockReset()
		.mockResolvedValueOnce(ready)
		.mockResolvedValueOnce({
			...ready,
			totalFiles: 2,
			files: 2,
			parsed: 2,
			status: "completed",
			saveError: "storage",
		})
		.mockResolvedValueOnce(null);
	render(<App />);
	const click = async (label: string) =>
		fireEvent.click(await screen.findByText(label));
	await click("Add your project here");
	await click("Folder");
	await screen.findByText(/#unsaved/);
	await click("Start audit");
	await screen.findByRole("alert");
	expect(screen.getByText("Start audit").hasAttribute("disabled")).toBe(true);
	await click("Open report");
	await click("Back");
	await click("Retry save");
	await screen.findByText("Open report");
	expect(screen.queryByRole("alert")).toBeNull();
	expect(vi.mocked(invoke).mock.lastCall?.[1]).not.toHaveProperty("report");
});
