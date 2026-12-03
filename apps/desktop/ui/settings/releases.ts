// The **Check for a newer version** link in Settings (SPEC.md §8.5
// `open_releases_page()`, §11 rules 7 and 8, ADR 0044, ADR 0045).
//
// Knock has no updater, so this link is the whole replacement for one: it asks the core to
// hand its own releases address to Windows, which starts the user's browser. The UI never
// supplies, builds or shows a URL, and makes no request of its own — it only invokes the
// command. The failure wording is the core's, shown as it came.
import { errorText } from "./core";

/** The one sentence of context above the link. Says why there is no updater. */
export const UPDATE_HELP =
	"Knock doesn't update itself. Check for a newer version opens Knock's releases page in your browser, so you can see whether a newer one is out.";

export const LINK = "Check for a newer version";
export const OPENING = "Opening…";

export type OpenState =
	| { kind: "idle" }
	/** `message` is the core's, in plain words. Never silent: every failure gets one. */
	| { kind: "failed"; message: string };

/**
 * Runs `open_releases_page()` and turns its answer into what the screen shows. A refusal,
 * a rejected call and a reply of the wrong shape all end as a message, never as silence.
 */
export async function openReleases(
	run: () => Promise<unknown>,
): Promise<OpenState> {
	let reply: unknown;
	try {
		reply = await run();
	} catch (e) {
		return { kind: "failed", message: errorText(e) };
	}
	if (reply && typeof reply === "object" && "ok" in reply) {
		const r = reply as { ok: unknown; message?: unknown };
		// The browser is Windows' to open: success means the shell took the address.
		if (r.ok === true) return { kind: "idle" };
		return { kind: "failed", message: errorText(r) };
	}
	return { kind: "failed", message: errorText(undefined) };
}
