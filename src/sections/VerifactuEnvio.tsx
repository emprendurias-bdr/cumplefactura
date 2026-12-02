/**
 * Envío a la AEAT: 1 Exportar XML (copia para ti) → 2 Comprobación previa (el sidecar revisa
 * certificado y entorno, sin llamar a la AEAT) → 3 Reintentar ahora. El envío lo hace solo la cola de
 * remisión (S4); «Reintentar ahora» lanza a mano la misma vuelta sobre todos los pendientes.
 * La contraseña del certificado se pide aquí en modo «Solo durante esta sesión» y vive en memoria.
 * Resultados en Callout: comprobación (lista o bloqueada con motivos traducidos) y respuesta de la
 * AEAT de la factura elegida (aceptada con CSV, con errores, rechazada o «Sin confirmar»).
 * Si la AEAT pidió esperar, el motivo dice a qué hora sale el siguiente.
 */
import { envLabel, errorText, t } from "../i18n/es";
import { clockTime } from "../lib/invoiceDate";
import { invoiceNumber } from "../lib/numberProposal";
import { Button } from "../ui/Button";
import { Callout } from "../ui/Callout";
import { Card } from "../ui/Card";
import { Field, Input } from "../ui/Field";
import { RemisionAviso } from "../shell/RemisionChip";
import type { Ctx } from "./ctx";

export function VerifactuEnvio({ m, vf }: Ctx) {
  const invoice = vf.selected;
  const issued = invoice?.status === "Issued";
  const pkgForThis = vf.submission && vf.submission.invoice_id === invoice?.id;
  const pre = pkgForThis ? vf.submitPreflight : null;
  const sent = vf.submitResult;
  const retryReason = !vf.remision?.pending
    ? t("envio.motivoAlDia")
    : vf.remisionRunning
      ? t("envio.motivoEnCurso")
      : vf.passwordMissing
        ? t("envio.motivoPassword")
        : null;
  const waiting = vf.waitUntil > Date.now() ? t("envio.motivoEspera", { h: clockTime(vf.waitUntil) }) : null;

  return (
    <Card title={t("envio.titulo")} label={t("envio.titulo")}>
      <ol className="cf-flow">
        <li>
          <span className="bdr-label">1</span>
          <Button onClick={() => invoice && void vf.exportXml(invoice.id)} disabled={!issued} reason={issued ? null : t("envio.motivoEmitida")}>
            {t("envio.exportarXml")}
          </Button>
          <span className="bdr-small bdr-muted">
            {pkgForThis && vf.xmlResult?.xsd_validated ? t("envio.xmlListo") : t("envio.xmlAyuda")}
          </span>
        </li>
        <li>
          <span className="bdr-label">2</span>
          <div className="cf-stack-sm">
            {vf.needsPassword ? (
              <Field label={t("envio.password")} help={t("envio.passwordAyuda")}>
                <Input
                  type="password"
                  autoComplete="off"
                  value={vf.certificatePassword}
                  onChange={(e) => vf.setCertificatePassword(e.target.value)}
                />
              </Field>
            ) : null}
            <div className="cf-row">
              <Button onClick={() => void vf.preflightSubmit()} disabled={!vf.canPreflight || !pkgForThis} reason={!pkgForThis ? t("envio.motivoXml") : vf.canPreflight ? null : t("envio.motivoPassword")}>
                {t("envio.comprobar")}
              </Button>
              {vf.certificatePassword ? (
                <Button variant="ghost" size="sm" onClick={() => vf.setCertificatePassword("")}>{t("envio.olvidar")}</Button>
              ) : null}
            </div>
          </div>
        </li>
        <li>
          <span className="bdr-label">3</span>
          <Button variant="primary" icon="send" onClick={() => void vf.retryNow()} disabled={!vf.canRetryNow} reason={retryReason}>
            {t("envio.enviar")}
          </Button>
          <span className="bdr-small bdr-muted">{waiting ?? t("envio.pendientesAyuda")}</span>
        </li>
      </ol>

      {pre ? (
        pre.status === "ready" ? (
          <Callout tone="ok" live title={t("envio.listoTitulo")}>
            {t("envio.listo", { entorno: envLabel(pre.endpoint_name) })}
            {pre.warnings.length ? <> {pre.warnings.map(errorText).join(" ")}</> : null}
          </Callout>
        ) : (
          <Callout tone="err" live title={t("envio.bloqueadoTitulo")}>
            {pre.blockers.map(errorText).join(" ")}
          </Callout>
        )
      ) : null}

      <RemisionAviso vf={vf} />
      {sent ? <Respuesta status={sent.status} csv={sent.csv} detail={sent.descripcion_error} onRetry={() => void vf.retryNow()} canRetry={vf.canRetryNow} n={invoice ? invoiceNumber(invoice) : null} /> : null}
      {m.sendingEnvironment === "production" ? (
        <Callout tone="warn" title={t("envio.produccionTitulo")}>{t("envio.produccion")}</Callout>
      ) : null}
      {!m.sendingEnabled ? (
        <Callout tone="neu" title={t("envio.apagadoTitulo")}>{t("envio.apagado")}</Callout>
      ) : null}
    </Card>
  );
}

function Respuesta({ status, csv, detail, onRetry, canRetry, n }: { status: string; csv: string | null; detail: string | null; onRetry: () => void; canRetry: boolean; n: string | null }) {
  if (status === "accepted") return <Callout tone="ok" live title={t("envio.aceptadaTitulo", { n: n ?? "" })}>{t("envio.csv")} <span className="m">{csv}</span></Callout>;
  if (status === "accepted_with_errors")
    return <Callout tone="warn" live title={t("envio.conErroresTitulo")}>{detail ?? ""} {t("envio.csv")} <span className="m">{csv}</span></Callout>;
  if (status === "rejected") return <Callout tone="err" live title={t("envio.rechazadaTitulo")}>{detail ?? t("envio.rechazada")}</Callout>;
  return (
    <Callout tone="warn" live title={t("envio.sinConfirmarTitulo")} actions={<Button variant="dark" onClick={onRetry} disabled={!canRetry}>{t("envio.reintentar")}</Button>}>
      {t("envio.sinConfirmar")}
    </Callout>
  );
}
