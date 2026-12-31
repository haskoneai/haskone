# Routing page plan

The Routing page (formerly Devices) becomes the place where haskone AI meets the local network. You can see who can use your AI, share it, hand out keys and look after the devices that use it. Until 2026-12-30 sharing lived only on the **Routing** page of the web dashboard ([Sharing on your network](../guide/ai.md#sharing-on-your-network)), and the app's page listed only the devices on the network. The background is in [network-and-ai.md](network-and-ai.md) (steps 2, 4 and 6 of its order of work).

**State on 2026-12-30:** built, with the tabs Sharing (which took in the Overview), Keys, Apps and Devices ([guide](../guide/devices.md)). The page is still behind **Labs**; taking it out is the owner's decision.

## Tabs

| Tab | What it shows | What it does |
| --- | --- | --- |
| **Overview** | Tiles: haskone AI (running, its address `http://127.0.0.1:31415/v1`, cloud and local models), sharing (on or off, the network address on port 31416), keys in use, requests and tokens through sharing today, devices online | Start or stop sharing; open the other tabs from the tiles |
| **Sharing** | Whether the network can reach haskone AI, the address for other devices and a **QR code** of the guest page | **Share on this network** / **Stop sharing** (the firewall rule for private networks, as on the dashboard today); copy the address |
| **Keys** | Every sharing key: name, used today against its limits, totals, last used and from which address, end date, on or off | **New key** (name, end date, daily requests and tokens). The new key shows once, with a QR code that signs a phone in and **Copy for a guest**. Turn a key off or on, delete it |
| **Devices** | Today's list, plus two columns: the key a device uses and its requests today. A device is matched to a key by the address the key was last used from | Rename (as today); **Make a key for this device**; turn its key off |

The dashboard has a fifth part since 2026-12-30, **Apps**: the builds of the local server, each with a switch that shares it ([guide](../guide/ai.md#sharing-your-apps)). The app gets the same tab.

## What it does not do

- It does not block a device from the network. That needs the router's admin access, which haskone does not have.
- No packet capture (kernel driver; not planned, see [network-and-ai.md](network-and-ai.md#consent-needed)).
- Message content is never shown or kept. Only counts are shown.

## Technical notes

- **Keys and usage:** the app reads and changes the store through `haskone_core::share` (`data/share/`), the same code the gateway uses. The app asks the gateway's local HTTP endpoints (`share::client`), so only the gateway writes the store. A new key is held in memory until **Done** and is never logged.
- **QR codes:** a small QR crate (for example `qrcode`, MIT/Apache-2.0) gives the modules, and GPUI draws them as squares. No image files. After adding it, run `node scripts/notices.mjs`.
- **Firewall:** same flow and consent as the dashboard's **Share on this network** (`share::firewall`): Windows asks for administrator approval once.
- **Text:** all new text goes in `locales/` (a new `routing.json`, or the existing devices keys), in 14 languages.

## Later

- Family and business roles, spending caps and a local-only switch ([Family and business controls](network-and-ai.md#family-and-business-controls)).
- Pairing with a 6-digit code instead of a key.
- HTTPS and a `.local` name for shared addresses.
