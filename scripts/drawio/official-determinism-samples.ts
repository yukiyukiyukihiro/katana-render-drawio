import { expect } from "bun:test";
import { spawnSync } from "node:child_process";
import path from "node:path";
import type { DeterminismChildMode } from "./official-runtime-determinism-child";

function sampleInChild(mode: DeterminismChildMode, timezone: string, locale?: string): string {
  const result = spawnSync(
    process.execPath,
    [path.join(import.meta.dir, "official-runtime-determinism-child.ts"), mode],
    {
      env: { ...process.env, TZ: timezone, ...(locale ? { LANG: locale, LC_ALL: locale } : {}) },
      encoding: "utf8",
    },
  );
  expect(result.status).toBe(0);
  expect(result.stderr).toBe("");
  return result.stdout;
}

export function sampleDateCallInTimezone(timezone: string): string {
  return sampleInChild("date-call", timezone);
}

export function sampleDateToStringInTimezone(timezone: string): string {
  return sampleInChild("date-string", timezone);
}

export function sampleLocaleCalls(
  timezone: string,
  locale: string,
): {
  date: string;
  string: string;
  time: string;
} {
  return JSON.parse(sampleInChild("locale", timezone, locale)) as {
    date: string;
    string: string;
    time: string;
  };
}

export function sampleFormattedPlaceholderInTimezone(timezone: string): string {
  return sampleInChild("formatted", timezone);
}
