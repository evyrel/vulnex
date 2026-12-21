import { defineConfig } from "vitest/config";
export default defineConfig({
	test: {
		environment: "node",
		setupFiles: ["tests/ui/setup.mjs"],
		maxWorkers: 1,
		hookTimeout: 30000,
		testTimeout: 15000,
	},
});
