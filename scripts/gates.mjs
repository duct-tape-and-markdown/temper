// Prints the build gates `.flume/declaration.ts` declares, one shell command per
// line in declared order, so CI runs the list the loop's ship runs and never a
// copy of it. A gate of another kind has no command to print, so the whole list
// refuses before any line is printed.
import { declaration } from "../.flume/declaration.ts";

const gates = declaration.gates.build;
const other = gates.find((gate) => gate.kind !== "shell");
if (other) {
  console.error(`gates: a build gate of kind \`${other.kind}\` has no shell command for CI to run`);
  process.exit(1);
}
for (const gate of gates) console.log(gate.command);
