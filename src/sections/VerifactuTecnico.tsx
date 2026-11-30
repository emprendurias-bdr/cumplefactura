/**
 * «Herramientas técnicas» de Verifactu, plegadas en un <details>: referencia del certificado en
 * el vault, entorno (id del puerto SOAP), rutas y huellas de los XML, detalle de la comprobación
 * previa, incidencias y última huella de la cadena, auditoría exportable y límites del sidecar.
 * Nada de esto aparece fuera de este bloque (regla de estados honestos).
 */
import { t } from "../i18n/es";
import { ActivityLog } from "../ui/ActivityLog";
import { Button } from "../ui/Button";
import { Field, Input } from "../ui/Field";
import { Pager } from "../ui/Pager";
import { TechDetails } from "../ui/TechDetails";
import type { Ctx } from "./ctx";
import { PathField } from "./PathField";

export function VerifactuTecnico({ m, vf }: Ctx) {
  const pre = vf.submitPreflight;
  const chain = m.fiscalChain;
  return (
    <TechDetails>
      <div className="cf-stack">
        <p className="bdr-small">{t("tecnico.limiteSidecar")}</p>
        <p className="bdr-small">{t("tecnico.limitePreflight")}</p>
        <div className="cf-form-grid">
          <Field label={t("tecnico.certificadoVault")} help={t("tecnico.certificadoAyuda")}>
            <Input mono value={vf.certificateRef} onChange={(e) => vf.setCertificateRef(e.target.value)} />
          </Field>
          <Field label={t("tecnico.endpoint")}>
            <Input mono value={m.sendingEndpoint} readOnly />
          </Field>
          <PathField m={m} label={t("tecnico.rutaXml")} path="xml" ext={["xml"]} />
          <PathField m={m} label={t("tecnico.rutaAnulacion")} path="cancelXml" ext={["xml"]} />
        </div>
        <dl className="cf-dl cf-dl--mono">
          <dt>{t("tecnico.xmlExportado")}</dt>
          <dd>{vf.xmlResult ? `${vf.xmlResult.status} · XSD ${vf.xmlResult.xsd_validated ? "OK" : "NO"} · ${vf.xmlResult.target_path}` : "—"}</dd>
          <dt>{t("tecnico.xmlAnulacion")}</dt>
          <dd>{vf.cancelXmlResult ? `${vf.cancelXmlResult.status} · ${vf.cancelXmlResult.target_path}` : "—"}</dd>
          <dt>{t("tecnico.paquete")}</dt>
          <dd>{vf.submission ? `export ${vf.submission.export_id} · sha256 ${vf.submission.xml_sha256}` : "—"}</dd>
          <dt>{t("tecnico.comprobacion")}</dt>
          <dd>
            {pre
              ? t("tecnico.comprobacionResumen", {
                  estado: pre.status,
                  entorno: pre.endpoint_name,
                  certificado: t(pre.certificate_loaded ? "tecnico.certCargado" : "tecnico.certNoCargado"),
                  origen: pre.certificate_source ?? "—",
                  aeat: t(pre.aeat_calls_enabled ? "comun.si" : "comun.no"),
                  produccion: t(pre.production_enabled ? "comun.si" : "comun.no"),
                  externa: t(pre.external_call_performed ? "comun.si" : "comun.no"),
                  bloqueos: pre.blockers.join(", ") || t("comun.ninguno"),
                })
              : "—"}
          </dd>
          <dt>{t("tecnico.respuesta")}</dt>
          <dd>{vf.submitResult ? `${vf.submitResult.status} · HTTP ${vf.submitResult.http_status ?? "—"} · ${vf.submitResult.estado_envio ?? "—"}/${vf.submitResult.estado_registro ?? "—"} · ${vf.submitResult.codigo_error ?? ""} ${vf.submitResult.soap_fault ?? ""}` : "—"}</dd>
          <dt>{t("tecnico.cadena")}</dt>
          <dd>{chain ? `${t("tecnico.cadenaResumen", { registros: chain.total_records, eventos: chain.audit_total_events, incidencias: chain.issue_count })} · ${chain.last_hash_by_company.map((h) => h.last_hash).join(", ") || "—"}` : "—"}</dd>
        </dl>
        {chain?.issues.length ? (
          <ul className="bdr-small">
            {chain.issues.map((issue) => (
              <li key={`${issue.record_id}-${issue.code}`}>
                <span className="m">{issue.severity}/{issue.code}</span> · {issue.message}
              </li>
            ))}
          </ul>
        ) : null}
        <div className="cf-row">
          <Button icon="download" onClick={() => void m.exportFiscalAudit()} disabled={m.audit.length === 0 && m.fiscalRecords.length === 0}>
            {t("tecnico.exportarAuditoria")}
          </Button>
          <span className="m bdr-small">{m.auditExportResult ? m.auditExportResult.target_path : m.paths.audit}</span>
        </div>
        <h3 className="bdr-h2">{t("tecnico.auditoria")}</h3>
        <ActivityLog
          label={t("tecnico.auditoria")}
          items={m.audit.map((item) => ({ id: item.id, when: item.occurred_at, what: item.action, who: item.actor, type: item.action }))}
        />
        <div className="cf-row">
          <Pager page={m.pages.audit} count={m.audit.length} onPage={(page) => void m.changePage("audit", page)} />
        </div>
      </div>
    </TechDetails>
  );
}
