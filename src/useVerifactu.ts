/**
 * Estado y llamadas del envío VERI*FACTU: XML, comprobación previa, cola de remisión (S4), lista
 * de envíos (F3) y contraseña del certificado.
 *
 * Cola (S4, Orden HAC/1177/2024, art. 16.4): `remision_run` remite en orden los registros
 * pendientes. La app la mueve sola al abrir, cuando cambian las facturas (emitir, anular), cada
 * hora y cuando acaba la espera que pidió la AEAT. «Reintentar ahora» lanza la misma vuelta a mano.
 * Con el envío real apagado, las vueltas automáticas no envían nada (lo comprueba Rust).
 * Sin firma XAdES (RD 1007/2023, art. 16.3): la AEAT autentica el certificado en la conexión.
 * Contraseña (ADR-002, modo «Solo durante esta sesión»): vive SOLO en el estado de React; nunca
 * en localStorage, SQLite ni logs, y se olvida al cerrar la app. En modo `env` va `null`.
 * En ese modo, sin contraseña la cola no se mueve sola y el chip lo avisa; con ella, solo tras una
 * comprobación previa correcta o «Reintentar ahora» (nunca al teclear: saldría a medias).
 */
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { errorText, t } from "./i18n/es";
import { action, need, run } from "./lib/action";
import { ISSUED_STATUSES } from "./lib/progress";
import { isMissingCommand, quiet } from "./lib/tauri";
import type {
  AnulacionRejection,
  RemisionStatus,
  SubmissionPackage,
  SubmitPreflight,
  VerifactuSubmissionSummary,
  VerifactuXmlResult,
} from "./types";
import { toast } from "./ui/Toast";
import type { Model } from "./useCumpleFactura";

/** Una hora: reintento mínimo de la Orden HAC/1177/2024, art. 16.4. */
export const RETRY_MS = 60 * 60 * 1000;
/** Cada cuánto se refresca la antigüedad del pendiente (el aviso de «más de una hora»). */
const STATUS_REFRESH_MS = 60 * 1000;
/** Margen tras la espera de la AEAT: salir justo en el límite podría llegar antes de tiempo. */
const WAIT_MARGIN_MS = 1000;

/** `true` si el registro pendiente más antiguo lleva más de una hora sin remitir. */
export function remisionOverdue(status: RemisionStatus | null, now = Date.now()): boolean {
  const oldest = status?.oldest_pending_at ? Date.parse(status.oldest_pending_at) : NaN;
  return Boolean(status?.pending) && Number.isFinite(oldest) && now - oldest > RETRY_MS;
}

export function useVerifactu(m: Model) {
  const [selectedId, setSelectedId] = useState<string>("");
  const [xmlResult, setXmlResult] = useState<VerifactuXmlResult | null>(null);
  const [cancelXmlResult, setCancelXmlResult] = useState<VerifactuXmlResult | null>(null);
  const [submission, setSubmission] = useState<SubmissionPackage | null>(null);
  const [exportsThisSession, setExports] = useState<SubmissionPackage[]>([]);
  const [certificateRef, setCertificateRef] = useState("vault://certs/empresa");
  const [certificatePassword, setCertificatePassword] = useState("");
  const [submitPreflight, setSubmitPreflight] = useState<SubmitPreflight | null>(null);
  const [submissions, setSubmissions] = useState<VerifactuSubmissionSummary[]>([]);
  const [submissionsAvailable, setSubmissionsAvailable] = useState(true);
  const [remision, setRemision] = useState<RemisionStatus | null>(null);
  const [remisionRunning, setRemisionRunning] = useState(false);

  const issuedInvoices = m.invoices.filter((item) => ISSUED_STATUSES.includes(item.status));
  const selected = m.invoices.find((item) => item.id === selectedId) ?? issuedInvoices[0] ?? null;
  const needsPassword = m.passwordMode !== "env";
  /** Modo sesión sin contraseña escrita: ni comprobación previa ni «Reintentar ahora». */
  const passwordMissing = needsPassword && !certificatePassword;
  const canPreflight = Boolean(submission) && !passwordMissing;
  const waitUntil = remision?.next_attempt_at ? Date.parse(remision.next_attempt_at) : 0;
  // Última respuesta guardada de la factura elegida (la lista va de la más reciente a la más antigua).
  const submitResult = submissions.find((row) => row.invoice_id === selected?.id) ?? null;
  // Las vueltas lanzadas por temporizador leen siempre lo último que escribió la persona.
  const latest = useRef({ certificateRef, certificatePassword, needsPassword, lastAttempt: remision?.last_attempt_at });
  latest.current = { certificateRef, certificatePassword, needsPassword, lastAttempt: remision?.last_attempt_at };
  // Contraseña de la última comprobación previa correcta: la única que usan las vueltas automáticas.
  const confirmedPassword = useRef("");

  /** S4: una vuelta de la cola. La automática va en silencio y no sale sin contraseña si hace falta. */
  async function runRemision(automatic: boolean) {
    const { certificateRef: ref, needsPassword: needs, lastAttempt } = latest.current;
    const password = automatic ? confirmedPassword.current : latest.current.certificatePassword;
    if (automatic && needs && !password) return loadRemision();
    setRemisionRunning(true);
    try {
      const call = () =>
        invoke<RemisionStatus>("remision_run", { certificateRef: ref, certificatePassword: needs ? password || null : null, automatic });
      const status = automatic ? await call() : await run(call);
      setRemision(status);
      // Solo si hubo intento: la respuesta a una anulación cambia la factura en Rust.
      if (status.last_attempt_at !== lastAttempt) {
        await loadSubmissions();
        await m.refreshData();
      }
    } catch (error) {
      // La manual ya avisó con toast (`run`); la automática no molesta: la siguiente vuelta reintenta.
      if (!isMissingCommand(error) && automatic) console.warn("remision_run", error);
    } finally {
      setRemisionRunning(false);
    }
  }

  async function loadRemision() {
    // Sin comando (navegador o versión anterior) no hay chip; un fallo puntual conserva el último estado.
    const status = await quiet(() => invoke<RemisionStatus>("remision_status"), null);
    if (status) setRemision(status);
  }

  // Al abrir la app y cada vez que se emite o anula: remitir lo nuevo. La clave es de ids y estados,
  // no del array: refrescar tras un intento fallido no debe lanzar otra vuelta en bucle.
  const invoicesKey = m.invoices.map((item) => `${item.id}:${item.status}`).join(",");
  useEffect(() => {
    void loadSubmissions();
    void runRemision(true);
  }, [invoicesKey]);

  // Reintento al menos cada hora (art. 16.4); la antigüedad del pendiente se refresca cada minuto.
  useEffect(() => {
    const retry = setInterval(() => void runRemision(true), RETRY_MS);
    const refresh = setInterval(() => void loadRemision(), STATUS_REFRESH_MS);
    return () => {
      clearInterval(retry);
      clearInterval(refresh);
    };
  }, []);

  // Cuando acaba la espera que pidió la AEAT (TiempoEsperaEnvio), sale el siguiente.
  useEffect(() => {
    if (!remision?.pending || !waitUntil) return;
    const timer = setTimeout(() => void runRemision(true), Math.max(0, waitUntil - Date.now()) + WAIT_MARGIN_MS);
    return () => clearTimeout(timer);
  }, [waitUntil, remision?.pending]);

  /** F3: `verifactu_submission_list`. Si el comando aún no existe, solo se ve el envío de esta sesión. */
  async function loadSubmissions() {
    const rows = await quiet(() => invoke<VerifactuSubmissionSummary[]>("verifactu_submission_list", { invoiceId: null }), null, (error) => {
      if (isMissingCommand(error)) setSubmissionsAvailable(false);
    });
    if (rows) {
      setSubmissions(rows);
      setSubmissionsAvailable(true);
    }
  }

  function selectInvoice(id: string) {
    setSelectedId(id);
    const pkg = exportsThisSession.find((item) => item.invoice_id === id) ?? null;
    setSubmission(pkg);
    setSubmitPreflight(null);
    if (!pkg) void recoverPendingAnulacion(id);
  }

  /** S1: tras reiniciar, la anulación pendiente se recupera de la base (no se puede volver a exportar). */
  async function recoverPendingAnulacion(invoiceId: string): Promise<SubmissionPackage | null> {
    if (m.invoices.find((item) => item.id === invoiceId)?.status !== "VoidPending") return null;
    const pkg = await quiet(() => invoke<SubmissionPackage | null>("verifactu_pending_anulacion", { invoiceId }), null);
    if (pkg) {
      setSubmission(pkg);
      setExports((current) => [pkg, ...current.filter((item) => item.invoice_id !== invoiceId)]);
    }
    return pkg;
  }

  /** El último XML exportado pasa a ser el que se envía; reinicia comprobación y envío. */
  function useForSubmission(invoiceId: string, result: VerifactuXmlResult) {
    const pkg = { invoice_id: invoiceId, export_id: result.export_id, xml_path: result.target_path, xml_sha256: result.xml_sha256 };
    setSubmission(pkg);
    setExports((current) => [pkg, ...current.filter((item) => item.invoice_id !== invoiceId)]);
    setSubmitPreflight(null);
  }

  const exportXml = action(
    t("ok.xml"),
    async (invoiceId: string) => {
      const result = await invoke<VerifactuXmlResult>("verifactu_xml_draft_export", { invoiceId, targetPath: m.takePath("xml") });
      return { invoiceId, result };
    },
    ({ invoiceId, result }) => {
      setSelectedId(invoiceId);
      setXmlResult(result);
      useForSubmission(invoiceId, result);
    },
  );

  /**
   * Anular: XML de anulación encadenado; la factura queda «Anulación pendiente» en Rust.
   * `sinRegistroPrevio` solo tras confirmarlo la persona (decisión 12.2); Rust lo vuelve a comprobar.
   */
  const exportCancelXml = action(
    t("ok.anulacion"),
    async (invoiceId: string, reason: string, sinRegistroPrevio = false) => {
      const result = await invoke<VerifactuXmlResult>("verifactu_xml_anulacion_draft_export", {
        invoiceId,
        targetPath: m.takePath("cancelXml"),
        reason,
        sinRegistroPrevio,
      });
      return { invoiceId, result };
    },
    async ({ invoiceId, result }) => {
      setCancelXmlResult(result);
      useForSubmission(invoiceId, result);
      await m.refreshData();
    },
  );

  /** S1b: códigos del rechazo de la última anulación; `null` si no la hay o si el comando no existe. Otro error sale en el toast. */
  function loadAnulacionRejection(invoiceId: string): Promise<AnulacionRejection | null> {
    return quiet(() => invoke<AnulacionRejection | null>("invoice_anulacion_rejection", { invoiceId }), null, (error) => {
      if (!isMissingCommand(error)) toast(errorText(error), "err");
    });
  }

  /** S1b: desistir de la anulación rechazada; la factura vuelve a Emitida en Rust. */
  const desistVoid = action(
    t("ok.desistir"),
    (invoiceId: string) => invoke<void>("invoice_void_desist", { invoiceId }),
    () => m.refreshData(),
  );

  /** Entrada de la comprobación previa: paquete exportado, certificado y contraseña en memoria. */
  const submitInput = (pkg: SubmissionPackage) => ({
    input: {
      ...pkg,
      certificate_ref: certificateRef,
      certificate_password: needsPassword ? certificatePassword || null : null,
    },
  });
  const preflightSubmit = action(
    null,
    async () => {
      const input = submitInput(need(submission, t("error.sinXml")));
      return { input, result: await invoke<SubmitPreflight>("verifactu_submit_preflight", input) };
    },
    ({ input, result }) => {
      setSubmitPreflight(result);
      if (result.status !== "ready") return;
      // Modo sesión: la cola se mueve con la contraseña comprobada, nunca con la que se está tecleando.
      confirmedPassword.current = input.input.certificate_password ?? "";
      if (remision?.pending) void runRemision(true);
    },
  );

  return {
    selected,
    selectedId: selected?.id ?? "",
    issuedInvoices,
    selectInvoice,
    xmlResult,
    cancelXmlResult,
    submission,
    exportsThisSession,
    certificateRef,
    setCertificateRef,
    certificatePassword,
    setCertificatePassword,
    needsPassword,
    passwordMissing,
    submitPreflight,
    submitResult,
    submissions,
    submissionsAvailable,
    waitUntil,
    canPreflight,
    exportXml,
    exportCancelXml,
    loadAnulacionRejection,
    desistVoid,
    preflightSubmit,
    remision,
    remisionRunning,
    /** «Reintentar ahora»: la misma vuelta de la cola, lanzada por la persona. */
    retryNow: () => runRemision(false),
    canRetryNow: Boolean(remision?.pending) && !remisionRunning && !passwordMissing,
  };
}

export type Verifactu = ReturnType<typeof useVerifactu>;
