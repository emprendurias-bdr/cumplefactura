// Sidecar smoke: arranca el binario cumplefactura-sidecar como lo hace la app y comprueba
// el handshake, la autenticación HMAC, que falla cerrado sin --allow-aeat y que termina
// al cerrarse stdin. Nunca pasa --allow-aeat: no puede llamar a la AEAT.
//
// Binario: <CARGO_TARGET_DIR|target>/release/cumplefactura-sidecar[.exe] (o CUMPLEFACTURA_SIDECAR_PATH).
import { randomBytes } from "node:crypto";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { bullets, evidenceMarkdown, finish, pathInfo, releaseBinary, sha256, startSidecar, writeEvidence } from "./lib.mjs";

const binary = process.env.CUMPLEFACTURA_SIDECAR_PATH?.trim() || releaseBinary("cumplefactura-sidecar");
const registro =
  '<sfLR:RegFactuSistemaFacturacion xmlns:sfLR="https://www2.agenciatributaria.gob.es/static_files/common/internet/dep/aplicaciones/es/aeat/tike/cont/ws/SuministroLR.xsd"/>';

const checks = {};

async function main() {
  if (!pathInfo(binary).is_file) throw new Error(`sidecar binary not found: ${binary}`);
  const vaultDir = mkdtempSync(join(tmpdir(), "cf-sidecar-smoke-"));
  let child;
  try {
    const sidecar = await startSidecar(binary, ["--vault-dir", vaultDir]);
    child = sidecar.child;
    const { handshake, post, exited } = sidecar;
    checks.handshake_port_reported = Number.isInteger(handshake.port) && handshake.port > 0;
    checks.handshake_pid_matches = handshake.pid === child.pid;
    const base = `http://127.0.0.1:${handshake.port}`;

    const health = await (await fetch(`${base}/healthz`)).json();
    checks.healthz_ok = health.status === "ok";
    checks.aeat_calls_disabled_by_default = health.aeat_calls_enabled === false;
    checks.production_disabled_by_default = health.production_enabled === false;

    const preflightBody = { endpoint_name: "SistemaVerifactuPruebas", certificate_ref: "vault://certs/smoke" };
    checks.wrong_hmac_rejected = (await post("/verifactu/submit-preflight", preflightBody, randomBytes(32))).status === 401;

    const preflight = await post("/verifactu/submit-preflight", preflightBody);
    checks.preflight_blocked_without_certificate =
      preflight.status === 200 &&
      preflight.json.status === "blocked" &&
      preflight.json.blockers.includes("certificate_not_found") &&
      preflight.json.blockers.includes("aeat_calls_disabled") &&
      preflight.json.external_call_performed === false;

    const submit = (endpoint_name) =>
      post("/verifactu/invoke-submit", {
        xml: registro,
        xml_sha256: sha256(registro),
        endpoint_name,
        certificate_ref: "vault://certs/smoke",
        timeout_seconds: 10,
      });
    const blocked = await submit("SistemaVerifactuPruebas");
    checks.submit_fail_closed = blocked.status === 409 && blocked.json.error === "aeat_calls_disabled";
    const production = await submit("SistemaVerifactu");
    checks.production_blocked = production.status === 409 && production.json.error === "production_endpoint_disabled";
    checks.no_external_call = [blocked, production].every((reply) => reply.json.external_call_performed === false);

    child.stdin.end();
    const code = await Promise.race([exited, new Promise((done) => setTimeout(() => done("timeout"), 5_000))]);
    checks.exits_when_stdin_closes = code !== "timeout";
  } finally {
    child?.kill();
    rmSync(vaultDir, { recursive: true, force: true });
  }
}

let error = null;
try {
  await main();
} catch (caught) {
  error = caught instanceof Error ? caught.message : String(caught);
}

// Suelo de comprobaciones (main registra 11): si se dejaran de registrar, el smoke no pasa en vacío.
const passed = !error && Object.keys(checks).length >= 10 && Object.values(checks).every(Boolean);
const result = {
  app: "CumpleFactura",
  generated_at: new Date().toISOString(),
  status: passed ? "passed" : "failed",
  binary,
  external_call_performed: false,
  checks,
  error,
  limits: [
    "The sidecar runs without --allow-aeat, so it cannot reach AEAT.",
    "It proves process lifecycle, HMAC boundary and fail-closed policy; real mTLS submission is verified manually with tools/homolog-verifactu.mjs.",
  ],
};
const md = evidenceMarkdown(
  "CumpleFactura sidecar smoke",
  result,
  { Checks: Object.entries(checks).map(([key, value]) => `- ${key}: ${value}`), Limits: bullets(result.limits) },
  [`Binary: \`${binary}\``, ...(error ? [`Error: ${error}`] : [])],
);
const { jsonPath, mdPath } = writeEvidence("sidecar-smoke", result, md);
finish("CumpleFactura sidecar smoke", passed, [jsonPath, mdPath], [jsonPath]);
