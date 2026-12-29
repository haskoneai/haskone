import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";
import { brand, brandNames, loadBrand, testIdentifier, token } from "../lib/brand.mjs";

test("derived names follow the brand's product name, executable and identifier", () => {
  const names = brandNames({ productName: "Contoso Monitor 2", identifier: "com.contoso.monitor", executable: "contoso" });
  assert.equal(names.token, "ContosoMonitor2");
  assert.equal(names.exe, "contoso.exe");
  assert.equal(names.serviceName, "ContosoMonitor2Privileged");
  assert.equal(names.serviceNameDev, "ContosoMonitor2PrivilegedDev");
  assert.equal(names.serviceFolder, "ContosoMonitor2 Privileged");
  assert.equal(names.serviceExe, "contoso-service.exe");
  assert.equal(names.taskmgrLauncher, "contoso-taskmgr-launcher.exe");
  assert.equal(names.uninstallKey, "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Contoso Monitor 2");
  assert.equal(testIdentifier("ui-shots", names), "com.contoso.monitor.test.ui-shots");
});

test("token keeps only ASCII letters and digits", () => {
  assert.equal(token("Café-Tool 3 ü"), "CafTool3");
  assert.throws(() => brandNames({ productName: "–", identifier: "a.b", executable: "x" }));
  assert.throws(() => brandNames({ productName: "X", identifier: "", executable: "x" }));
});

test("the default brand's names, which resources/app.json does not repeat", () => {
  const app = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../resources/app.json"), "utf8"));
  const haskone = loadBrand("haskone");
  for (const key of ["productName", "identifier", "publisher", "copyright", "homepage"]) assert.equal(app[key], undefined, key);
  assert.equal(haskone.productName, "haskone");
  assert.equal(haskone.identifier, "dev.haskone.app");
  assert.equal(haskone.exe, "haskone.exe");
  assert.equal(haskone.serviceName, "haskonePrivileged");
  assert.ok(brand.testPrefix.endsWith(".test."));
  assert.throws(() => loadBrand("../brands"));
});
