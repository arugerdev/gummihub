import { useHub } from "../hub";
import { useText, type Messages } from "../i18n";
import type { Game, Problem } from "../ipc";
import { list } from "./format";

function explainProblem(problem: Problem, t: Messages, language: string, game: Game) {
  switch (problem.kind) {
    case "needsLoader":
      return t.ofGame[game].needsLoader(problem.name);
    case "requires":
      return problem.found === null
        ? t.problem.requires(problem.name, problem.other, problem.range)
        : t.problem.requiresOther(problem.name, problem.other, problem.range, problem.found);
    case "cycle":
      return t.problem.cycle(list(problem.names, language));
    default:
      return t.problem[problem.kind](problem.name, problem.other);
  }
}

/** Why some mods cannot be used together. */
export function ProblemList({ problems }: { problems: Problem[] }) {
  const { t, language } = useText();
  const { game } = useHub();
  if (problems.length === 0) return null;
  return (
    <ul>
      {problems.map((problem, index) => (
        <li key={index}>{explainProblem(problem, t, language, game)}</li>
      ))}
    </ul>
  );
}
