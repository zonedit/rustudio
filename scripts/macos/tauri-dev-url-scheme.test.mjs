import assert from "node:assert/strict";
import test from "node:test";

import {
  INSTALLED_APP_PATH,
  INSTALLED_BUNDLE_IDENTIFIER,
  defaultHandlerSwiftEnv,
  defaultHandlerSwiftProgram,
  setDefaultUrlSchemeHandler,
} from "./tauri-dev-url-scheme.mjs";

test("swift helper reads scheme and bundle id from the environment", () => {
  const program = defaultHandlerSwiftProgram();
  assert.match(program, /LSSetDefaultHandlerForURLScheme/);
  assert.match(program, /RUSTUDIO_URL_SCHEME/);
  assert.match(program, /RUSTUDIO_HANDLER_BUNDLE_ID/);
});

test("dev session can restore the installed app as the rustudio handler", () => {
  assert.equal(INSTALLED_APP_PATH, "/Applications/Rustudio.app");
  assert.equal(INSTALLED_BUNDLE_IDENTIFIER, "top.rustudio.desktop");
  assert.deepEqual(defaultHandlerSwiftEnv("rustudio", "top.rustudio.desktop.dev"), {
    RUSTUDIO_URL_SCHEME: "rustudio",
    RUSTUDIO_HANDLER_BUNDLE_ID: "top.rustudio.desktop.dev",
  });
});

test("setDefaultUrlSchemeHandler invokes swift with the handler environment", () => {
  const spawn = (command, args, options) => {
    assert.equal(command, "swift");
    assert.equal(args[0], "-e");
    assert.match(args[1], /LSSetDefaultHandlerForURLScheme/);
    assert.equal(options.env.RUSTUDIO_URL_SCHEME, "rustudio");
    assert.equal(options.env.RUSTUDIO_HANDLER_BUNDLE_ID, "top.rustudio.desktop.dev");
    return { status: 0, stderr: "" };
  };

  setDefaultUrlSchemeHandler("rustudio", "top.rustudio.desktop.dev", spawn);
});
