import assert from "node:assert/strict";
import test from "node:test";

import { devAppInfoPlist } from "./tauri-dev-plist.mjs";

test("dev app Info.plist claims the rustudio URL scheme so links open Rustudio Dev", () => {
  const plist = devAppInfoPlist("0.0.143");

  assert.match(plist, /<key>CFBundleIdentifier<\/key>\s*<string>top\.rustudio\.desktop\.dev<\/string>/);
  assert.match(plist, /<key>CFBundleURLSchemes<\/key>\s*<array>\s*<string>rustudio<\/string>\s*<\/array>/);
  assert.match(plist, /<key>CFBundleURLName<\/key>\s*<string>rustudio<\/string>/);
});
