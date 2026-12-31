# System monitor

This page describes the **System monitor** section on the Settings page: the switches that show or hide the tabs that watch this PC.

## Switches

The switches, their state in a new installation and what each tab shows:

| Setting | New installation | What the tab shows |
| --- | --- | --- |
| System monitor | On | Shows the tabs switched on below, or hides them all. Also in the page bar's **⋯** menu |
| Processes | Off | Running programs, what they use, and ending them; see [Processes](../processes.md) |
| Resources | On | Live charts of the processor, memory, disks, network and graphics; see [Resources](../performance.md) |
| Services | Off | Windows services; see [Services](../services.md#services-page) |
| Startup | Off | Programs that start at sign-in; see [Startup](../services.md#startup-page) |
| Connections | Off | Network connections and the programs that own them; see [Connections](../connections.md) |
| Timeline | On | Past readings and what was busy then; see [Timeline](../history.md) |

An installation in use from before these switches keeps every tab. The other tabs, such as Welcome, Localhost, Intelligence and hask, always stay.

- Turning **System monitor** off keeps your choice of tabs for when you turn it on again. If no tab was chosen, Resources and Timeline come on.
- Hiding the tab you are on takes you to the page set in [Open on](startup.md).
- Whatever leads to a hidden tab still opens it, such as **Show in Processes**, a notification, or Ctrl+F on a page without a search box. Its tab stays until you leave it.
- Ctrl+1 to Ctrl+9, Ctrl+0 and Ctrl+Tab count only the tabs shown.

## Labs

**Labs**, the last switch in this section, shows features still in progress. It is off by default. Turned on, it shows:

- the [Routing](../devices.md) page;
- the **Usage** tab on the [Intelligence](../ai.md) page, and **Keys** in its Models tab. hask, the chat, stays without Labs: the Overview tab starts the router it talks through.

As with the other switches, a link to a hidden page or tab still opens it, and what those features keep (devices seen, keys, usage) is kept while they are hidden.

## What Keeps Running

The switches change what the window shows, not what haskone does in the background:

- **Timeline** keeps recording while its tab is hidden. To stop recording, turn off **Record history** in [Data and history](data.md). [System insights](ai-access.md) can then no longer answer questions about earlier readings.
- [Rules](rules.md), the tray icon, the desktop and taskbar monitors and alerts go on.
- [System insights](ai-access.md), which lets AI clients ask about this PC, has its own switch on the Intelligence page.
