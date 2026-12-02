/**
 * SourceBreakdown (design.md §7.12): de dónde sale una cifra calculada. Bloque --surface-2 con
 * las líneas (concepto · importe) y el total, más el chip de origen CALCULADA (neu): en la app
 * todas las cifras las calcula Rust o el editor. Sin estado.
 */
import { t } from "../i18n/es";
import { formatCents } from "../lib/moneyFormat";
import { StatusChip } from "./StatusChip";

const CALCULADA = { tone: "neu", label: "origen.calculada" } as const;

type Props = { rows: { label: string; cents: number }[]; total: { label: string; cents: number } };

export function SourceBreakdown({ rows, total }: Props) {
  return (
    <div className="bdr-source" aria-label={t("origen.desglose")} role="group">
      <div className="cf-row cf-between">
        <span className="bdr-label">{t("origen.desglose")}</span>
        <StatusChip status={CALCULADA} />
      </div>
      {rows.map((row) => (
        <div key={row.label} className="bdr-source__row">
          <span>{row.label}</span>
          <span>{formatCents(row.cents)}</span>
        </div>
      ))}
      <div className="bdr-source__row bdr-source__total">
        <span>{total.label}</span>
        <span>{formatCents(total.cents)}</span>
      </div>
    </div>
  );
}
