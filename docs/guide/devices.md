# Routing

The Routing page is still in progress: it shows when [Labs](settings/monitoring.md#labs) is on in Settings. It is where haskone AI meets your network, in four tabs: **Sharing**, **Keys**, **Apps** and **Devices**.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../../docs/images/guide/routing-en-dark.png">
<img src="../../docs/images/guide/routing-en-light.png" alt="Routing page, Sharing tab: cards for the keys in use, the requests today, the shared apps and the devices online, above a QR code, the address for other devices and the address for apps">
</picture>

What sharing is, and what it lets others do, is in [Sharing on your network](ai.md#sharing-on-your-network). The same settings are on the **Routing** page of the [dashboard in the browser](ai.md#the-dashboard-in-the-browser); a change in one shows in the other.

## Sharing

The first tab says whether other devices can use haskone AI. haskone AI must be running; **Start haskone AI** is at the top right.

- **Share on this network** and **Stop sharing** open and close it to the network. The first time, Windows asks for administrator approval.
- **Address for other devices** opens hask's page for guests. While sharing is on, a **QR code** of it is next to it: scan it with a phone on the same network. The page asks for a key.
- **Address for apps** is for programs that work with OpenAI's API. They need a key as well.
- The addresses contain this PC's address on the network, which the router can change, for example after a restart. Links and apps set up earlier then stop working: use the address and QR code the page shows now. To keep one address, reserve it for this PC in your router's settings, often called DHCP reservation.

The PC has to be on a private network. If Windows treats your network as public, change it in the network's properties in Windows Settings.

## Keys

Each person or device gets a key of its own. The table shows what each used today against its limits, when it was last used, when it ends and whether it works. The switch at the end of a row turns a key off and on again.

- **New key** asks for a name, after how many days the key ends, and how many requests and tokens it can use a day. Leave a limit empty for none.
- The new key shows **once**, as text and as a QR code that opens the guest page with the key filled in. **Copy link** copies the same as a link, and **Copy key** the key alone. Anyone who has them can use the key, so give them only to the person they are for. **Done** hides the key.
- Scan that QR code with the phone, or open the link on the other device. On the guest page you can also paste the key, which starts with `sk-haskone-share-`. The name you gave the key does not work there.
- On a phone, the guest page puts the message box at the bottom and the shared apps in a strip to swipe. **Menu** holds the saved chats, the model, what the key has used and the address for apps.
- haskone does not keep the key itself, so an old QR code cannot be shown again. To sign in another time, select the key and choose **New QR code**. The entry keeps its name, limits and totals but gets a new key, and devices that used the old one have to sign in again.
- Select a key for its totals and the addresses it was used from, and to **remove** it.

## Apps

The builds on your [local server](dev-stack.md), each with a switch that [shares it](ai.md#sharing-your-apps). Select a shared app for its address, a QR code of it, and a button that opens it.

## Devices

The other devices on the local network as this PC knows them: routers, computers, phones, printers, TVs and anything else that has talked to it lately. haskone reads the list Windows already keeps (the neighbour table, what `arp -a` shows) with normal rights. It sends nothing to the devices and does not scan the network, unless you turn on [getting device details](#getting-device-details).

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../../docs/images/guide/devices-en-dark.png">
<img src="../../docs/images/guide/devices-en-light.png" alt="Routing page: cards for the devices online, the router, this PC's address and private addresses, above a list of the router, a laptop, a printer, phones, a TV, a speaker and a device not seen lately, each with its type, address, maker, hardware address and status">
</picture>

### Cards

Four cards above the list show:

| Card | Shows |
| --- | --- |
| Devices | How many devices are listed, and how many of them are online now |
| Router | The router's address and name |
| This PC | This PC's own address on the network |
| Private addresses | How many devices hide their hardware address |

The cards are hidden when the window is less than 600 pixels high.

### List

The list starts with the router, then the devices that are online, then the rest, each in order of address. Click a column heading to sort by it; the title bar's search finds devices by type, name, address, maker or hardware address.

| Column | Contents |
| --- | --- |
| Type | What the device is: router, computer, phone or tablet, printer, TV, speaker, media device, network box or other |
| Name | The name you gave the device, else the name it gives itself when asked, else the name the network gives it, else its model, else what it seems to be from its maker (such as "Google Nest or Chromecast", "Echo or Fire TV", "Roku player", "Sonos speaker", a network box from a maker of routers and switches, or "Contoso device") |
| Address | Its IPv4 address, or IPv6 when it has no IPv4 address |
| Maker | Who made its network hardware, from the first half of its hardware address |
| Hardware address | Its MAC address |
| Key | The sharing key last used from its address |
| Status | **Online** when it answered lately; otherwise when it was last seen |

The icon and the type show what the device says it is when asked; otherwise they are a guess from its name, model and maker. Only the router is known for sure.

- **Which networks count.** Only networks that lead to the internet (with a default route) are listed, so the internal networks of WSL, Hyper-V and VPNs stay out.
- **When devices appear.** A device appears once it has talked to this PC. A device that is on but quiet may not be listed until it does.
- **Devices that left.** A device that drops out of the Windows list stays listed as not seen lately until haskone closes. haskone keeps no history of devices between runs yet.
- **Private addresses.** Phones, tablets and many laptops make up a hardware address for each network, for privacy. Their maker is unknown, and they can show up as a new device on another day.

### Details and names

Select a device to see its type, addresses, hardware address, maker, model (when it says), and when haskone first and last saw it. **Connected from this PC** lists the programs on this PC that have connections open to the device, with how many each has, from the same list as the Connections page. With device details on, the pane also shows what the device **offers** (casting, AirPlay, printing, Fire TV casting or Android TV remote) and how fast it **answers a ping**. **Make a key for this device** opens a new key with the device's name. Click **Rename** to give it a name of your own, and press Enter or **Save**. Clearing the box gives the device back the name the network gives it. Names are kept in the settings by hardware address, so a device that changes its address keeps its name, but one that makes up a new hardware address does not.

### Where names and makers come from

- **Names:** haskone asks Windows for the name of each address, in the background, at most once every 30 minutes per address. Windows answers from the network's name service (usually the router), NetBIOS or LLMNR, all on the local network.
- **Makers:** from a list of makers by hardware address prefix built into haskone, made from the IEEE registry (see `scripts/makers.mjs`). No lookup is made on the internet.

### Getting device details

Most devices do not give their name to the network's name service, so many show only their maker, such as "Google device". Many of them do describe themselves when asked. **Get device details** in the note above the list, or at the top of the page, turns this on; it is off until you do.

While it is on and the page is open, Windows asks the local network what is on it every 5 minutes, the way File Explorer's Network view does: multicast DNS (DNS-SD) and UPnP. The answers take about half a minute; the note above the list says while it asks. Devices that answer show:

- **The name their owner gave them**, such as the room name of a Google Cast or Nest speaker set in the Google Home app, a Roku's name, or the name of an Apple device.
- **Their model**, such as "Nest Audio" or "Chromecast Ultra", in the details and as the name when there is no other.
- **What they are**, for the icon: a TV, speaker, printer, phone, computer or router.
- **Their maker**, for a device with a made-up hardware address that says who made it.
- **What they offer**, from the kind of question they answer: casting, AirPlay, printing, Fire TV casting or Android TV remote.

In the same round haskone sends one ping (ICMP echo, with normal rights) to each device that is online and has an IPv4 address, and shows how many milliseconds it took to answer, or that it does not answer pings. Many phones and some computers do not.

The questions are Google Cast, AirPlay, Apple devices, printers (IPP), Fire TV and Android TV over DNS-SD, and UPnP devices that are present. An answer is matched to a row by its address, by the hardware address an IPv6 address was made from, or through another answer from the same device. Phones rarely answer: a phone with a private hardware address may stay "Phone or tablet", and **Rename** is the way to name it.

The questions stay on the local network. **Stop getting details** turns it off and forgets the answers and ping times; haskone keeps them in memory only.
