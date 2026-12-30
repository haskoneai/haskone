# Board: one place where agents, people and devices ask and tell

Status: plan, 2026-12-28. Step 1 is built: the store (`haskone_core::board`) and the Board tab in haskone Lite. This page extends [network and AI](network-and-ai.md) (sharing keys, the Devices page) and the [AI plan](ai-plan.md).

## Why

Coding agents, scripts and devices all want the owner's attention now and then: an agent needs a yes before it deletes a folder, a backup finished, the printer is out of toner, a guest asks for the Wi-Fi password. Today each says it in its own window, or not at all. The Board is one list, on the PC and on the phone, that sorts what needs an answer from what can wait.

The idea comes from [Board](https://github.com/brijr/board) by Bridger Tower (MIT): an agent server on a private network where agents post questions and status, and the owner answers from a phone. haskone takes the idea, not the code (Board runs on Bun, on macOS and Linux only), and builds it into the engine that both apps share.

## What it is

A card is one thing said to the owner. It has:

| Field | Meaning |
| --- | --- |
| Lane | **Needs you** (a question or an approval that waits for an answer) or **No rush** (news: done, failed, low on something) |
| From | Who posted it: a member (see below) |
| Title and text | Short, plain words; text is optional |
| Choices | For a question: the answers offered ("Allow", "Deny"), or free text |
| Answer | Who answered, with what, and when |
| Ends | When an unanswered question stops waiting (its poster then gets "no answer") |

Everything else is a view of the cards: **Needs you** (open questions, oldest first), **No rush** (news not yet read), and the **Feed** (everything, newest first, kept for 30 days by default).

## Members

| Member | How it joins | How it posts |
| --- | --- | --- |
| **This PC's agents and scripts** | Nothing to do: they run as the owner | The `haskone-dev board` command (step 1), and an MCP server for agents that speak MCP (step 2) |
| **People on the network** | A sharing key from the Routing page, with "Board" ticked | The guest page and the phone page (step 3) |
| **Devices** | Seen on the Devices page; the owner names one and ticks "May post" | A small HTTP post with its own key (webhook), or MQTT for devices that already speak it (step 4) |
| **The app itself** | Built in | haskone's own alerts: the internet is down, an unknown device joined, a site stopped |

A member has a name, a kind (agent, person, device, app) and what it may do: post news, ask questions, answer, or see the Board. A sharing key gains a `board` permission; nothing that can see the Board is added without the owner.

## Answers

- On the PC: in haskone (the Board page) or haskone Lite (its Board tab), and from a notification.
- On the phone: the guest page grows a Board view for keys that may answer (step 3).
- By the poster: `haskone-dev board wait <id>` waits for the answer and prints it, so a script or an agent can ask and go on.

A question that ends unanswered is closed as "no answer"; the poster decides what that means. Nothing on the Board runs a command by itself: an answer is only text that goes back to whoever asked.

## Alerts

- **On the PC:** a Windows notification for a new "Needs you" card, at most one a minute per poster.
- **On the phone, on the same network:** the phone page shows a count, and the browser's own notification while it is open. A push notification while the page is closed needs HTTPS (a web push service needs a secure page) and the internet; that waits for HTTPS on the PC's name ([network and AI](network-and-ai.md), "Next").
- **Away from home:** not in this plan. The Board listens on this PC and the local network only, as the sharing gateway does.

## Privacy and safety

- **Off the network by default.** Steps 1 and 2 are local to the PC. The network side uses the sharing gateway's port and its firewall rule, which the owner already agreed to for sharing; it adds no new rule.
- **Keys, not addresses.** A device is never trusted for its IP or MAC address, which are easy to copy; it posts with a key the owner made for it.
- **What is kept.** Cards are a JSON file in the stack's data folder (`data/board/`). Logs never contain card text, names or keys, only counts.
- **Limits.** Each member has a posting limit (default 60 cards an hour), and a card's text is cut at 4,000 characters, so a broken script can't fill the Board.

## Where it lives

- **Engine:** `haskone_core::board`: the cards, the members, the lanes, the store and its limits, with tests. Both apps use it.
- **Command:** `haskone-dev board post | ask | wait | list | answer` (in `crates/haskone-cli`).
- **Network:** routes on the sharing gateway (`/board/...`) in step 3, with the sharing key check that is already there.
- **haskone:** a Board page in the dashboard (GPUI).
- **haskone Lite:** a Board tab (React), through Tauri commands.

## Order of work

1. **Store, command and Lite tab.** `haskone_core::board` with tests; Lite shows Needs you, No rush and the Feed, answers questions, and marks news read. Posting from Lite itself is there to try it.
2. **Agents.** `haskone-dev board` for scripts and agents; then an MCP server (`haskone-dev board mcp`, over standard input and output) with `ask`, `tell` and `wait`, and a line in the agent setup that adds it.
3. **People.** The `board` permission on sharing keys, gateway routes, and a Board view on the guest page.
4. **Devices.** "May post" on the Devices page, device keys, a webhook address, then MQTT.
5. **haskone's own page and alerts.** The GPUI Board page, notifications, and the app's own cards.

## Open points

- Whether answers from a phone need a second step for risky questions (for example, a PIN for "Allow delete").
- How long the Feed is kept, and whether a family wants separate Boards per person.
- MQTT means a broker; whether to run one (Mosquitto) as part of the stack or to talk only to one that exists.
