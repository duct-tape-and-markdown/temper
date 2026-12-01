import { file, text } from "@dtmd/temper/claude-code";
import { memory } from "../kinds.ts";

export const memory_CLAUDE = memory({
  name: "CLAUDE",
  prose: file(import.meta.url, "./CLAUDE.md"),
});
