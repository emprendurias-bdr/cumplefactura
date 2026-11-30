// Matriz de evidencias (paso evidence_matrix del gate).
//
// Qué comprueba: que cada fila de la sección «## Matrix» de REGULATORY_EVIDENCE_MATRIX.md
//   cumple las reglas comunes (lib.mjs: matrixRowErrors), que existen las rutas citadas
//   entre comillas invertidas en Source/Evidence y que «## Live Limits» declara los límites
//   obligatorios. No escribe evidencia: solo informa por consola.
// Cómo se ejecuta: `npm run validate:evidence-matrix` (o `node tools/verify-regulatory-evidence.mjs`).
// Variables de entorno: ninguna.
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { errorCollector, finish, matrixRowErrors, parseMatrixRows, root } from "./lib.mjs";

const matrix = readFileSync(resolve(root, "REGULATORY_EVIDENCE_MATRIX.md"), "utf8");
const { errors, fail } = errorCollector();

function backtickTokens(value) {
  return [...value.matchAll(/`([^`]+)`/g)].map((match) => match[1].trim());
}

function looksLikeCheckablePath(token) {
  if (token.startsWith("/")) {
    return false;
  }
  if (/^[A-Za-z]:[\\/]/.test(token)) {
    return true;
  }
  if (token.startsWith(".") || token.includes("/") || token.includes("\\")) {
    return true;
  }
  return existsSync(resolve(root, token));
}

function pathExists(token) {
  if (/^[A-Za-z]:[\\/]/.test(token)) {
    return existsSync(token);
  }
  return existsSync(resolve(root, token));
}

const rows = parseMatrixRows(matrix);
matrixRowErrors(rows).forEach(fail);

let checkedPaths = 0;

rows.forEach((row, index) => {
  const rowNumber = index + 1;
  for (const token of [...backtickTokens(row.source), ...backtickTokens(row.evidence)]) {
    if (!looksLikeCheckablePath(token)) {
      continue;
    }
    checkedPaths += 1;
    if (!pathExists(token)) {
      fail(`Row ${rowNumber} (${row.promise}) references missing path: ${token}`);
    }
  }
});

const liveLimits = matrix.split("## Live Limits")[1] ?? "";
for (const requiredLimit of [
  "No AEAT network transmission",
  "sidecar",
  "not legal advice",
  "Desktop Tauri E2E default mode is preflight",
]) {
  if (!liveLimits.toLowerCase().includes(requiredLimit.toLowerCase())) {
    fail(`Live limits missing required disclosure: ${requiredLimit}`);
  }
}

finish(
  "Regulatory evidence matrix",
  errors.length === 0,
  [`Rows: ${rows.length}`, `Checked path references: ${checkedPaths}`],
  errors.map((error) => `- ${error}`),
);
