import { expect, test, vi } from "vitest";
import { LINK, openReleases, UPDATE_HELP } from "./releases";

// The core's wording when the shell wouldn't start a browser (`NO_BROWSER` in main.rs).
const NO_BROWSER =
	"Knock couldn't open your browser. The releases page is at github.com/bandaranayake/knock/releases.";
const UNKNOWN = "Something went wrong inside Knock. Please try again.";

test("the link invokes the command, with no arguments and no URL", async () => {
	const run = vi.fn(async () => ({ ok: true }));
	expect(await openReleases(run)).toEqual({ kind: "idle" });
	expect(run).toHaveBeenCalledTimes(1);
	// The UI passes nothing: the address is the core's constant (ADR 0045).
	expect(run).toHaveBeenCalledWith();
});

test("a refusal shows the core's message, unchanged", async () => {
	expect(
		await openReleases(async () => ({ ok: false, message: NO_BROWSER })),
	).toEqual({ kind: "failed", message: NO_BROWSER });
});

test("a rejected call is handled too, and never silently", async () => {
	expect(await openReleases(() => Promise.reject(NO_BROWSER))).toEqual({
		kind: "failed",
		message: NO_BROWSER,
	});
	expect(
		await openReleases(() => Promise.reject(new Error(NO_BROWSER))),
	).toEqual({ kind: "failed", message: NO_BROWSER });
});

test("a reply the core shouldn't send still says something", async () => {
	for (const reply of [
		undefined,
		null,
		"ok",
		42,
		{},
		{ ok: false },
		{ ok: false, message: "" },
		{ ok: "true" },
	])
		expect(await openReleases(async () => reply)).toEqual({
			kind: "failed",
			message: UNKNOWN,
		});
});

test("the link and its one line of context are plain, and name no address", async () => {
	expect(LINK).toBe("Check for a newer version");
	// ADR 0044: the sentence says Knock doesn't update itself and what the link does.
	expect(UPDATE_HELP).toContain("doesn't update itself");
	expect(UPDATE_HELP).toContain("in your browser");
	// The UI's own wording holds no URL; only the core's failure message names the page.
	expect(`${LINK} ${UPDATE_HELP}`).not.toMatch(/https?:|github|\.com/);
});
