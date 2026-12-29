// The Devices page's made-up network (src-gpui/src/frontend/pages/devices.rs):
// fictitious makers, documentation addresses (192.0.2.0/24) and locally
// administered hardware addresses. What a device tells about itself (its own
// name, model, offers and ping) shows only once "Get device details" is on.

/** The device types (argus-view-logic `net_devices::Kind`). */
export type DeviceKind = "router" | "phone" | "computer" | "printer" | "screen" | "speaker" | "cast" | "network" | "device";

export interface NetDevice {
  mac: string;
  address: string;
  kind: DeviceKind;
  /** The maker read from the hardware address; empty for a made-up one. */
  maker: string;
  /** The name Windows already knows (NetBIOS), before any details. */
  known?: string;
  /** What the device answers once details are on. */
  answers?: { name: string; model: string; offers: string[] };
  /** The ping in milliseconds while details are on; undefined: no answer. */
  ping?: number;
  /** Programs on this PC connected to it, with their counts. */
  talks?: [string, number][];
  online: boolean;
  /** The time it was last seen, while away. */
  seen?: string;
  firstSeen: string;
  privateMac?: boolean;
}

export const ownAddress = "192.0.2.24";

export const netDevices: NetDevice[] = [
  {
    mac: "02:1a:7c:30:00:01",
    address: "192.0.2.1",
    kind: "router",
    maker: "Contoso",
    answers: { name: "Contoso AX3000", model: "AX3000", offers: [] },
    ping: 2,
    online: true,
    firstSeen: "11-02 09:14",
  },
  {
    mac: "02:4e:21:8a:10:22",
    address: "192.0.2.10",
    kind: "network",
    maker: "Wingtip",
    known: "WINGTIP-NAS",
    answers: { name: "Wingtip NAS", model: "DS4 Plus", offers: [] },
    ping: 1,
    talks: [["explorer.exe", 2], ["backup.exe", 1]],
    online: true,
    firstSeen: "11-02 09:15",
  },
  {
    mac: "02:9c:05:61:44:13",
    address: "192.0.2.17",
    kind: "computer",
    maker: "Fabrikam",
    known: "CONTOSO-LT-07",
    ping: 3,
    talks: [["msedge.exe", 1]],
    online: true,
    firstSeen: "11-18 14:02",
  },
  {
    mac: "02:52:b3:0e:77:45",
    address: "192.0.2.31",
    kind: "printer",
    maker: "Fabrikam",
    answers: { name: "Office printer", model: "Fabrikam LJ-M2", offers: ["打印", "AirPlay"] },
    ping: 4,
    online: true,
    firstSeen: "11-03 10:40",
  },
  {
    mac: "02:6d:1f:c2:35:08",
    address: "192.0.2.44",
    kind: "speaker",
    maker: "Northwind Audio",
    answers: { name: "Living room speaker", model: "Northwind Sound One", offers: ["投屏", "AirPlay"] },
    ping: 6,
    online: true,
    firstSeen: "11-06 19:22",
  },
  {
    mac: "02:30:88:d4:91:5c",
    address: "192.0.2.52",
    kind: "screen",
    maker: "Tailspin",
    answers: { name: "Bedroom TV", model: "Tailspin Vision 55", offers: ["投屏", "Android TV 遥控"] },
    ping: 9,
    online: true,
    firstSeen: "11-06 19:40",
  },
  {
    mac: "06:e2:4b:17:a0:3f",
    address: "192.0.2.63",
    kind: "phone",
    maker: "",
    online: true,
    firstSeen: "12-26 07:51",
    privateMac: true,
  },
  {
    mac: "02:71:c9:5a:2b:60",
    address: "192.0.2.70",
    kind: "cast",
    maker: "Tailspin",
    answers: { name: "Kitchen stream stick", model: "Tailspin Stream Stick", offers: ["投屏"] },
    online: false,
    seen: "12-26 08:15",
    firstSeen: "11-21 18:05",
  },
  {
    mac: "0a:3b:96:e8:52:71",
    address: "192.0.2.86",
    kind: "phone",
    maker: "",
    online: false,
    seen: "12-25 21:40",
    firstSeen: "12-20 17:33",
    privateMac: true,
  },
];
