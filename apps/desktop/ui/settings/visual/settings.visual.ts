import { expect, type Page, test } from "@playwright/test";

// Setup (§10.4) and Settings against the fake core in settings/dev/mock.html, in the
// Windows light and dark app themes.
const THEMES = ["light", "dark"] as const;
type Theme = (typeof THEMES)[number];

async function open(page: Page, query: string, theme: Theme = "light") {
	await page.setViewportSize({ width: 640, height: 720 });
	await page.emulateMedia({ colorScheme: theme });
	await page.goto(`/settings/dev/mock.html?${query}`);
	await page.addStyleTag({ content: "#log { display: none }" });
	await expect(page.locator("h1")).toBeVisible();
}

const click = (page: Page, name: string) =>
	page.getByRole("button", { name, exact: true }).click();

const heading = (page: Page, name: string) =>
	expect(page.getByRole("heading", { level: 1, name })).toBeVisible();

const calls = (page: Page) =>
	page.evaluate(
		() => (globalThis as unknown as { __calls: [string, unknown][] }).__calls,
	);

/** WCAG AA: every visible text against the background it sits on (§10.5). */
async function expectContrast(page: Page) {
	const low = await page.evaluate(() => {
		const rgb = (c: string) => (c.match(/[\d.]+/g) ?? []).map(Number);
		const lum = (c: number[]) => {
			const [r, g, b] = c
				.slice(0, 3)
				.map((v) => v / 255)
				.map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
			return 0.2126 * (r ?? 0) + 0.7152 * (g ?? 0) + 0.0722 * (b ?? 0);
		};
		const background = (el: Element | null): number[] => {
			for (let e = el; e; e = e.parentElement) {
				const c = rgb(getComputedStyle(e).backgroundColor);
				if (c.length === 3 || (c[3] ?? 0) > 0) return c;
			}
			return rgb(getComputedStyle(document.documentElement).backgroundColor);
		};
		const out: string[] = [];
		const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
		while (walk.nextNode()) {
			const node = walk.currentNode;
			const el = node.parentElement;
			if (
				!el ||
				!node.textContent?.trim() ||
				el.closest("#log, :disabled, .sr-only")
			)
				continue;
			const a = lum(rgb(getComputedStyle(el).color));
			const b = lum(background(el));
			const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
			if (ratio < 4.5)
				out.push(`${node.textContent.trim()}: ${ratio.toFixed(2)}`);
		}
		return out;
	});
	expect(low).toEqual([]);
}

async function shot(page: Page, name: string) {
	await expectContrast(page);
	await expect(page).toHaveScreenshot(`${name}.png`, { fullPage: true });
}

/** One part of a screen, for something that sits below the fold. */
async function shotOf(page: Page, name: string, selector: string) {
	await expectContrast(page);
	await expect(page.locator(selector)).toHaveScreenshot(`${name}.png`);
}

/**
 * A clipboard that records what it was given, or refuses the way Windows can
 * (ADR 0038). Call before `open`.
 */
const clipboard = (page: Page, mode: "ok" | "refuse") =>
	page.addInitScript((m) => {
		const copied: string[] = [];
		(globalThis as unknown as { __copied: string[] }).__copied = copied;
		Object.defineProperty(navigator, "clipboard", {
			configurable: true,
			value: {
				writeText: async (text: string) => {
					if (m === "refuse") throw new Error("NotAllowedError");
					copied.push(text);
				},
			},
		});
	}, mode);

const copied = (page: Page) =>
	page.evaluate(
		() => (globalThis as unknown as { __copied: string[] }).__copied,
	);

/** What `get_diagnostics()` answers, straight from the mocked core. */
const diagnostics = (page: Page) =>
	page.evaluate(
		() =>
			globalThis.__TAURI__?.core.invoke("get_diagnostics") as Promise<{
				version: string;
				text: string;
			}>,
	);

const report = (page: Page) => page.locator(".report");

// The way to each screen from the start of the flow, with two displays.
const TO_SIGNIN = ["Start", "Next", "Confirm and connect", "Next"];
const TO_TEST = [...TO_SIGNIN, "Yes, start with Windows"];
const SCREENS: [string, string, string[]][] = [
	["welcome", "", []],
	["welcome-server-error", "server=fail", []],
	["taskbar", "", ["Start"]],
	["connect", "", ["Start", "Next"]],
	["connect-already", "installed=1", ["Start", "Next"]],
	["connect-invalid-json", "preview=invalid", ["Start", "Next"]],
	["connect-write-failed", "apply=fail", TO_SIGNIN.slice(0, 3)],
	["connected", "", TO_SIGNIN.slice(0, 3)],
	["connected-no-backup", "empty=1", TO_SIGNIN.slice(0, 3)],
	["signin", "", TO_SIGNIN],
	["test", "", TO_TEST],
	["test-played", "", [...TO_TEST, "Play a test knock"]],
	["test-missed", "", [...TO_TEST, "Play a test knock", "No, I didn't"]],
	["done", "", [...TO_TEST, "Play a test knock", "Yes, I saw it"]],
];

// The way to each Repair screen (ADR 0023). Claude Code's entries point at the old port.
const BROKEN = "server=fail&installed=1";
const REPAIR_SCREENS: [string, string, string[]][] = [
	["start", BROKEN, []],
	["start-fallback", "installed=1", []],
	["failed", `${BROKEN}&fix=fail`, ["Repair"]],
	["connect", BROKEN, ["Repair"]],
	[
		"connect-write-failed",
		`${BROKEN}&apply=fail`,
		["Repair", "Confirm and connect"],
	],
	["repaired", BROKEN, ["Repair", "Back"]],
	["fixed", BROKEN, ["Repair", "Confirm and connect"]],
];

for (const theme of THEMES) {
	for (const [name, query, path] of SCREENS)
		test(`setup: ${name}, ${theme}`, async ({ page }) => {
			await open(page, `setup=1&${query}`, theme);
			for (const b of path) await click(page, b);
			await expect(page.getByText("Reading your")).toHaveCount(0);
			await shot(page, `setup-${name}-${theme}`);
		});

	for (const [name, query, path] of REPAIR_SCREENS)
		test(`repair: ${name}, ${theme}`, async ({ page }) => {
			await open(page, `repair=1&${query}`, theme);
			for (const b of path) await click(page, b);
			await expect(page.getByText("Reading your")).toHaveCount(0);
			await expect(
				page.getByRole("button", { name: "Repairing…" }),
			).toHaveCount(0);
			await shot(page, `repair-${name}-${theme}`);
		});

	test(`repair: the new connection in the exact change, ${theme}`, async ({
		page,
	}) => {
		await open(page, "repair=1&server=fail&installed=1", theme);
		await click(page, "Repair");
		await page.getByText("Show the exact change").click();
		await expect(page.locator(".diff .add")).toContainText(["51874"]);
		await expect(page.locator(".diff .del")).toContainText(["47615"]);
		await shot(page, `repair-connect-diff-${theme}`);
	});

	test(`settings: can't listen, with Repair, ${theme}`, async ({ page }) => {
		await open(page, "installed=1&server=fail", theme);
		await expect(page.locator(".checks li")).toHaveCount(3);
		await shot(page, `settings-server-error-${theme}`);
	});

	test(`setup: the exact change, opened, ${theme}`, async ({ page }) => {
		await open(page, "setup=1&monitors=1", theme);
		await click(page, "Start");
		await page.getByText("Show the exact change").click();
		await expect(page.locator(".diff")).toBeVisible();
		await shot(page, `setup-connect-diff-${theme}`);
	});

	test(`settings, ${theme}`, async ({ page }) => {
		await open(page, "installed=1", theme);
		await expect(page.locator(".checks li")).toHaveCount(3);
		await shot(page, `settings-${theme}`);
	});

	// The "Which taskbar" choice: two displays, one display, and a saved display that's gone.
	for (const [name, query] of [
		["two-displays", "monitors=2"],
		["one-display", "monitors=1"],
		["display-missing", "monitor=monitor-GONE-9"],
	] as const)
		test(`settings: taskbar, ${name}, ${theme}`, async ({ page }) => {
			await open(page, `installed=1&${query}`, theme);
			await expect(page.locator(".checks li")).toHaveCount(3);
			await shot(page, `settings-taskbar-${name}-${theme}`);
		});

	test(`settings: remove, confirm and done, ${theme}`, async ({ page }) => {
		await open(page, "installed=1", theme);
		await expect(page.locator(".checks li")).toHaveCount(3);
		await click(page, "Remove Knock from Claude Code");
		await expect(
			page.getByRole("region", { name: "Remove Knock from Claude Code?" }),
		).toBeVisible();
		await shot(page, `settings-remove-confirm-${theme}`);
		await click(page, "Confirm and remove");
		await expect(
			page.getByText("Knock was removed from Claude Code."),
		).toBeVisible();
		await expect(
			page.getByText("Knock isn't connected, so it can't see"),
		).toBeVisible();
		await shot(page, `settings-removed-${theme}`);
	});

	// Report a problem: the version line and Copy diagnostics (ADR 0038).
	test(`settings: report a problem, ${theme}`, async ({ page }) => {
		await open(page, "installed=1", theme);
		await expect(page.locator(".checks li")).toHaveCount(3);
		await expect(report(page).locator(".version")).toHaveText(
			"Knock 0.3.0-beta.1",
		);
		// The Check for a newer version link sits beside it (ADR 0044, ADR 0045).
		await expect(
			report(page).getByRole("button", { name: "Check for a newer version" }),
		).toBeVisible();
		await shotOf(page, `settings-report-${theme}`, ".report");
	});

	// ADR 0045: a browser that won't start is said in plain words, never silence.
	test(`settings: the releases page wouldn't open, ${theme}`, async ({
		page,
	}) => {
		await open(page, "installed=1&releases=fail", theme);
		await expect(page.locator(".checks li")).toHaveCount(3);
		await click(page, "Check for a newer version");
		await expect(report(page).getByRole("alert")).toContainText(
			"Knock couldn't open your browser.",
		);
		await shotOf(page, `settings-report-update-failed-${theme}`, ".report");
	});

	test(`settings: copied confirmation, ${theme}`, async ({ page }) => {
		await clipboard(page, "ok");
		await open(page, "installed=1", theme);
		await expect(page.locator(".checks li")).toHaveCount(3);
		await click(page, "Copy diagnostics");
		await expect(report(page).locator("[role=status]")).toHaveText(
			"Copied. Paste it into your bug report.",
		);
		await shotOf(page, `settings-report-copied-${theme}`, ".report");
	});

	test(`settings: a refused clipboard, ${theme}`, async ({ page }) => {
		await clipboard(page, "refuse");
		await open(page, "installed=1", theme);
		await expect(page.locator(".checks li")).toHaveCount(3);
		await click(page, "Copy diagnostics");
		await expect(report(page).getByRole("alert")).toContainText(
			"Windows didn't let Knock use the clipboard",
		);
		await shotOf(page, `settings-report-refused-${theme}`, ".report");
	});

	test(`settings: errors, ${theme}`, async ({ page }) => {
		await open(page, "save=fail", theme);
		await expect(page.locator(".checks li")).toHaveCount(3);
		await page.getByLabel("Remind me after (minutes)").fill("0");
		await page.getByLabel("Quiet from").focus();
		await page.getByLabel("Pause notifications").click();
		await expect(page.getByRole("alert")).toHaveCount(2);
		await page.getByLabel("Quiet from").blur();
		await shot(page, `settings-errors-${theme}`);
	});
}

test("setup skips the taskbar step with one display", async ({ page }) => {
	await open(page, "setup=1&monitors=1");
	await expect(page.getByText("Step 1 of 5")).toBeVisible();
	await click(page, "Start");
	await heading(page, "Connect Knock to Claude Code");
	await expect(page.getByText("Step 2 of 5")).toBeVisible();
});

test("choosing a taskbar saves it right away", async ({ page }) => {
	await open(page, "setup=1");
	await click(page, "Start");
	await page.getByLabel("Display 3: Generic PnP Monitor, 1920 × 1080").check();
	expect(await calls(page)).toContainEqual([
		"update_settings",
		{ patch: { monitor: "monitor-GSM5B7F-3" } },
	]);
	await page.getByLabel("DELL U2720Q (main display), 2560 × 1440").check();
	expect(await calls(page)).toContainEqual([
		"update_settings",
		{ patch: { monitor: "primary" } },
	]);
});

test("no settings file before: says there was nothing to back up", async ({
	page,
}) => {
	await open(page, "setup=1&monitors=1&empty=1");
	await click(page, "Start");
	await expect(
		page.getByText("This file doesn't exist yet, so Knock will create it."),
	).toBeVisible();
	await click(page, "Confirm and connect");
	await heading(page, "Knock is connected to Claude Code");
	await expect(
		page.getByText(
			"There was no settings file yet, so there was nothing to back up.",
		),
	).toBeVisible();
	await expect(page.locator(".path")).toHaveCount(0);
});

test("invalid JSON: the message, Back, and nothing written", async ({
	page,
}) => {
	await open(page, "setup=1&monitors=1&preview=invalid");
	await click(page, "Start");
	await heading(page, "Knock can't change your Claude Code settings yet");
	await expect(page.getByRole("alert")).toContainText("mistake on line 4");
	await expect(page.getByRole("button")).toHaveText(["Back"]);
	await click(page, "Back");
	await heading(page, "Welcome to Knock");
	const names = (await calls(page)).map(([c]) => c);
	expect(names).toContain("setup_preview_hooks");
	expect(names).not.toContain("setup_apply_hooks");
});

test("the whole setup by keyboard alone; focus moves to each new screen", async ({
	page,
}) => {
	await open(page, "setup=1");
	const press = async (name: string) => {
		for (let i = 0; i < 12; i++) {
			await page.keyboard.press("Tab");
			const focused = await page.evaluate(
				() => document.activeElement?.textContent,
			);
			if (focused === name) return page.keyboard.press("Enter");
		}
		throw new Error(`could not reach ${name} with Tab`);
	};
	const focused = (name: string) =>
		expect(page.getByRole("heading", { level: 1, name })).toBeFocused();

	await focused("Welcome to Knock");
	await press("Start");
	await focused("Which taskbar should Knock sit on?");
	await page.keyboard.press("Tab");
	await page.keyboard.press("ArrowDown");
	await press("Next");
	await focused("Connect Knock to Claude Code");
	await press("Confirm and connect");
	await focused("Knock is connected to Claude Code");
	await expect(page.locator(".path")).toHaveText(/backups\\settings\./);
	await press("Next");
	await press("No, I'll start it myself");
	await focused("Try a test knock");
	await press("Play a test knock");
	await expect(page.getByText("Did you see it knock?")).toBeVisible();
	await press("Yes, I saw it");
	await focused("Knock is ready");
	await expect(
		page.getByText(
			"already open connect within about 10 seconds; no restart needed",
		),
	).toBeVisible();
	await expect(
		page.getByText(
			"right-click the fox icon near the clock (you may need the ^ arrow) and choose Settings",
		),
	).toBeVisible();
	await press("Finish");
	// The mock has no window to close, so the app shows Settings instead.
	await heading(page, "Knock Settings");

	const sent = await calls(page);
	expect(sent).toContainEqual([
		"update_settings",
		{ patch: { monitor: "monitor-GSM5B7F-2" } },
	]);
	expect(sent).toContainEqual([
		"update_settings",
		{ patch: { launchAtSignIn: false } },
	]);
	expect(sent.map(([c]) => c)).toEqual(
		expect.arrayContaining(["setup_apply_hooks", "play_test_knock"]),
	);
});

test("Back on every setup screen; Not now opens Settings", async ({ page }) => {
	await open(page, "setup=1");
	for (const b of [...TO_TEST, "Play a test knock", "Yes, I saw it"])
		await click(page, b);
	const titles = [await page.locator("h1").innerText()];
	for (let i = 0; i < 5; i++) {
		await click(page, "Back");
		titles.push(await page.locator("h1").innerText());
	}
	expect(titles).toEqual([
		"Knock is ready",
		"Try a test knock",
		"Start Knock when you sign in?",
		"Knock is connected to Claude Code",
		"Which taskbar should Knock sit on?",
		"Welcome to Knock",
	]);
	await click(page, "Not now");
	await heading(page, "Knock Settings");
});

test("Settings: invalid values are explained and never sent; valid ones are", async ({
	page,
}) => {
	await open(page, "");
	const stall = page.getByLabel("Call a session stuck after (minutes)");
	await stall.fill("1441");
	await stall.press("Enter");
	await expect(page.getByRole("alert")).toHaveText(
		"Enter a whole number of minutes from 1 to 1440 (1440 minutes is one day).",
	);
	await expect(stall).toHaveAttribute("aria-invalid", "true");
	expect((await calls(page)).map(([c]) => c)).not.toContain("update_settings");
	await stall.fill("15");
	await stall.press("Enter");
	await expect(page.getByRole("alert")).toHaveCount(0);
	expect(await calls(page)).toContainEqual([
		"update_settings",
		{ patch: { stallMinutes: 15 } },
	]);

	await page.getByLabel("Quiet hours").check();
	await page.getByLabel("Quiet from").fill("21:30");
	await page.getByLabel("Quiet from").blur();
	expect(await calls(page)).toContainEqual([
		"update_settings",
		{ patch: { quietHours: { enabled: true, start: "21:30", end: "08:00" } } },
	]);
	await page.getByLabel("Large").check();
	await page.getByLabel("Start Knock when I sign in to Windows").check();
	await expect(page.getByLabel("Large")).toBeChecked();
	await expect(
		page.getByLabel("Start Knock when I sign in to Windows"),
	).toBeChecked();
});

test("Settings: every control has a label and a one-line explanation; no sounds control", async ({
	page,
}) => {
	await open(page, "");
	const unexplained = await page.locator("main input").evaluateAll((els) =>
		els
			.filter((el) => {
				const input = el as HTMLInputElement;
				const described = (input.closest("fieldset") ?? input)
					.getAttribute("aria-describedby")
					?.split(" ")
					.some((id) => document.getElementById(id)?.textContent);
				return input.labels?.length === 0 || !described;
			})
			.map((el) => el.outerHTML),
	);
	expect(unexplained).toEqual([]);
	await expect(page.getByLabel(/sound/i)).toHaveCount(0);
	await click(page, "Run setup again");
	await heading(page, "Welcome to Knock");
});

test("Repair: two clicks, in order, then Settings shows the connection is fine", async ({
	page,
}) => {
	await open(page, "repair=1&server=fail&installed=1");
	await expect(page).toHaveTitle("Repair Knock");
	await heading(page, "Knock can't listen for Claude Code");
	await expect(
		page.getByText("Another program on this PC took the connection"),
	).toBeVisible();
	await expect(page.getByText("Step 1 of 3")).toBeVisible();
	await click(page, "Repair");
	await heading(page, "Connect Knock to Claude Code");
	await expect(page.getByText("Knock is already connected")).toHaveCount(0);
	await click(page, "Confirm and connect");
	await heading(page, "Knock is fixed");
	await expect(page.locator(".path")).toHaveText(/backups\\settings\./);
	const names = (await calls(page)).map(([c]) => c);
	const at = (c: string) => names.indexOf(c);
	expect(at("repair_server")).toBeGreaterThan(-1);
	expect(at("setup_preview_hooks")).toBeGreaterThan(at("repair_server"));
	expect(at("setup_apply_hooks")).toBeGreaterThan(at("setup_preview_hooks"));
	await click(page, "Finish");
	// The mock has no window to close, so the app shows Settings, read afresh.
	await heading(page, "Knock Settings");
	await expect(page.locator(".banner")).toHaveCount(0);
	await expect(page.locator(".checks .bad")).toHaveCount(0);
});

test("Repair: the fallback when the core gives no reason", async ({ page }) => {
	await open(page, "repair=1");
	await expect(
		page.getByText(
			"Another program on this PC is using the connection Knock had. Knock can pick a new one.",
			{ exact: true },
		),
	).toBeVisible();
});

test("Repair: a failure shows the core's message and Try again; Not now opens Settings", async ({
	page,
}) => {
	await open(page, "repair=1&server=fail&fix=fail");
	await click(page, "Repair");
	await expect(page.getByRole("alert")).toHaveText(
		"Knock couldn't find a free connection. Restart your PC, then open Knock and try again.",
	);
	await click(page, "Try again");
	await expect(page.getByRole("button", { name: "Try again" })).toBeVisible();
	const names = (await calls(page)).map(([c]) => c);
	expect(names.filter((c) => c === "repair_server")).toHaveLength(2);
	expect(names).not.toContain("setup_preview_hooks");
	await click(page, "Not now");
	await heading(page, "Knock Settings");
	await expect(page.locator(".banner")).toBeVisible();
});

test("Repair by keyboard alone; focus moves to each new screen", async ({
	page,
}) => {
	await open(page, "repair=1&server=fail&installed=1");
	const focused = (name: string) =>
		expect(page.getByRole("heading", { level: 1, name })).toBeFocused();
	const press = async (name: string) => {
		for (let i = 0; i < 8; i++) {
			await page.keyboard.press("Tab");
			const text = await page.evaluate(
				() => document.activeElement?.textContent,
			);
			if (text === name) return page.keyboard.press("Enter");
		}
		throw new Error(`could not reach ${name} with Tab`);
	};
	await focused("Knock can't listen for Claude Code");
	await press("Repair");
	await focused("Connect Knock to Claude Code");
	await press("Confirm and connect");
	await focused("Knock is fixed");
});

for (const where of ["banner", "health check"] as const)
	test(`Settings: Repair in the ${where} goes straight to Connect`, async ({
		page,
	}) => {
		await open(page, "installed=1&server=fail");
		const banner = page.getByRole("region", {
			name: "Knock can't listen for Claude Code",
		});
		await expect(banner.getByRole("alert")).toHaveText(
			"Another program on this PC took the connection Knock uses to hear from Claude Code.",
		);
		const row = page.locator(".checks .bad");
		await expect(row).toContainText(
			"Knock isn't listening for Claude Code. Choose Repair to fix it.",
		);
		await (where === "banner" ? banner : row)
			.getByRole("button", { name: "Repair", exact: true })
			.click();
		await heading(page, "Connect Knock to Claude Code");
		expect((await calls(page)).map(([c]) => c)).toContain("repair_server");
		await click(page, "Confirm and connect");
		await heading(page, "Knock is fixed");
	});

test("Settings: no banner and no Repair while Knock is listening", async ({
	page,
}) => {
	await open(page, "installed=1");
	await expect(page.locator(".checks li")).toHaveCount(3);
	await expect(page.getByRole("button", { name: "Repair" })).toHaveCount(0);
});

test("Settings: Copy diagnostics copies the core's text, exactly as the core wrote it", async ({
	page,
}) => {
	await clipboard(page, "ok");
	await open(page, "installed=1");
	const diag = await diagnostics(page);
	expect(diag.text).toContain("Knock 0.3.0-beta.1");
	expect(await copied(page)).toEqual([]);
	await click(page, "Copy diagnostics");
	// The core's text, unchanged: nothing added, nothing removed.
	expect(await copied(page)).toEqual([diag.text]);
	await expect(report(page).locator("[role=status]")).toHaveText(
		"Copied. Paste it into your bug report.",
	);
	await expect(report(page).getByRole("alert")).toHaveCount(0);
	// Reachable and usable by keyboard alone.
	const button = page.getByRole("button", { name: "Copy diagnostics" });
	await button.focus();
	await page.keyboard.press("Enter");
	expect(await copied(page)).toEqual([diag.text, diag.text]);
});

test("Settings: Check for a newer version asks the core to open the page, by keyboard too", async ({
	page,
}) => {
	await open(page, "installed=1");
	const link = page.getByRole("button", { name: "Check for a newer version" });
	// Beside the version, in the Report a problem block (ADR 0038, ADR 0044).
	await expect(report(page).locator(".update")).toContainText([
		"Knock 0.3.0-beta.1",
	]);
	await expect(
		page.getByText(
			"Knock doesn't update itself. Check for a newer version opens Knock's releases page in your browser, so you can see whether a newer one is out.",
		),
	).toBeVisible();
	// Nothing to click straight through to a web page: no link the UI could navigate.
	await expect(report(page).locator("a")).toHaveCount(0);

	await link.click();
	const open_calls = (await calls(page)).filter(
		([c]) => c === "open_releases_page",
	);
	// No argument: the address is the core's constant.
	expect(open_calls).toEqual([["open_releases_page", {}]]);
	await expect(report(page).getByRole("alert")).toHaveCount(0);

	await link.focus();
	await page.keyboard.press("Enter");
	expect(
		(await calls(page)).filter(([c]) => c === "open_releases_page"),
	).toHaveLength(2);
});

test("Settings: a browser that won't open is explained, and the link still works", async ({
	page,
}) => {
	await open(page, "installed=1&releases=fail");
	await click(page, "Check for a newer version");
	await expect(report(page).getByRole("alert")).toHaveText(
		"Knock couldn't open your browser. The releases page is at github.com/bandaranayake/knock/releases.",
	);
	// Still a button, not a dead end: pressing it again tries again.
	await click(page, "Check for a newer version");
	expect(
		(await calls(page)).filter(([c]) => c === "open_releases_page"),
	).toHaveLength(2);
});

test("Settings: no version line and no placeholder when diagnostics fail", async ({
	page,
}) => {
	await open(page, "installed=1&diag=fail");
	await expect(page.locator(".checks li")).toHaveCount(3);
	await expect(
		page.getByRole("heading", { level: 3, name: "Report a problem" }),
	).toBeVisible();
	await expect(report(page).locator(".version")).toHaveCount(0);
	await expect(report(page).getByRole("alert")).toHaveCount(0);
	await expect(report(page).locator("[role=status]")).toHaveText("");
	// Pressing it anyway explains the problem; it never fails silently.
	await click(page, "Copy diagnostics");
	await expect(report(page).getByRole("alert")).toHaveText(
		"Knock couldn't gather the details just now. Please try again.",
	);
	await expect(page.getByLabel("Diagnostics to copy")).toHaveCount(0);
});

test("Settings: a refused clipboard leaves the details selectable", async ({
	page,
}) => {
	await clipboard(page, "refuse");
	await open(page, "installed=1");
	const diag = await diagnostics(page);
	await click(page, "Copy diagnostics");
	await expect(report(page).getByRole("alert")).toHaveText(
		"Windows didn't let Knock use the clipboard. The details are below: select them and press Ctrl+C to copy them yourself.",
	);
	await expect(page.getByLabel("Diagnostics to copy")).toHaveValue(diag.text);
	await expect(report(page).locator("[role=status]")).toHaveText("");
});

const taskbar = (page: Page) =>
	page.getByRole("group", { name: "Which taskbar" });
const MISSING =
	"The display you chose isn't connected, so Knock is using the main display for now. Pick one to fix this.";

test("Settings: choosing a taskbar saves it right away", async ({ page }) => {
	await open(page, "");
	await expect(
		taskbar(page).getByLabel("DELL U2720Q (main display), 2560 × 1440"),
	).toBeChecked();
	await expect(page.getByText(MISSING)).toHaveCount(0);
	await taskbar(page)
		.getByLabel("Display 2: Generic PnP Monitor, 1920 × 1080")
		.check();
	expect(await calls(page)).toContainEqual([
		"update_settings",
		{ patch: { monitor: "monitor-GSM5B7F-2" } },
	]);
	await expect(
		taskbar(page).getByLabel("Display 2: Generic PnP Monitor, 1920 × 1080"),
	).toBeChecked();
	await taskbar(page)
		.getByLabel("DELL U2720Q (main display), 2560 × 1440")
		.check();
	expect(await calls(page)).toContainEqual([
		"update_settings",
		{ patch: { monitor: "primary" } },
	]);
});

test("Settings: one display, no choice, one plain line", async ({ page }) => {
	await open(page, "monitors=1");
	await expect(
		page.getByText("Only one display is connected, so Knock uses its taskbar."),
	).toBeVisible();
	await expect(taskbar(page)).toHaveCount(0);
});

test("Settings: a chosen display that isn't connected; picking one fixes it", async ({
	page,
}) => {
	await open(page, "monitor=monitor-GONE-9");
	await expect(taskbar(page).getByRole("radio")).toHaveCount(3);
	for (const r of await taskbar(page).getByRole("radio").all())
		await expect(r).not.toBeChecked();
	await expect(taskbar(page)).toHaveAccessibleDescription(new RegExp(MISSING));
	await taskbar(page)
		.getByLabel("Display 3: Generic PnP Monitor, 1920 × 1080")
		.check();
	expect(await calls(page)).toContainEqual([
		"update_settings",
		{ patch: { monitor: "monitor-GSM5B7F-3" } },
	]);
	await expect(page.getByText(MISSING)).toHaveCount(0);
});

test("Settings: the display list is read again when the window comes back", async ({
	page,
}) => {
	await open(page, "monitors=1");
	await expect(page.getByText("Only one display is connected")).toBeVisible();
	await page.evaluate(() => {
		(globalThis as unknown as { __setMonitors(n: number): void }).__setMonitors(
			2,
		);
		window.dispatchEvent(new Event("focus"));
	});
	await expect(taskbar(page).getByRole("radio")).toHaveCount(2);
	await expect(page.getByText("Only one display is connected")).toHaveCount(0);
});
