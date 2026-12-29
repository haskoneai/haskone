import assert from "node:assert/strict";
import test from "node:test";
import { brandDocument } from "../../website/scripts/content.mjs";

const names = { productName: "Contoso Monitor", executable: "contoso", identifier: "com.contoso.monitor" };

test("the guide names the brand, its programs and folders", () => {
  assert.equal(
    brandDocument("Argus 运行时 `argus --mcp`；`argus|claude`；C:\\Program Files\\Argus\\argus.exe", names),
    "Contoso Monitor 运行时 `contoso --mcp`；`contoso|claude`；C:\\Program Files\\Contoso Monitor\\contoso.exe",
  );
  assert.equal(
    brandDocument("ArgusPrivileged, argus-service.exe, argus-taskmgr-ui.exe, argus-launcher.exe, %APPDATA%\\dev.argus.taskmanager", names),
    "ContosoMonitorPrivileged, contoso-service.exe, contoso-taskmgr-ui.exe, contoso-launcher.exe, %APPDATA%\\com.contoso.monitor",
  );
});

test("names the program keeps and addresses stay as written", () => {
  const kept = "argus.log, .argus-history, --argus-service, argus-core, argustask.com, [repo](https://github.com/Ray-lea/Argus/issues/1)";
  assert.equal(brandDocument(kept, names), kept);
});
