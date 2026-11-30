/**
 * «Se numerará A-129 al emitir»: solo con la vista previa de Rust de la misma empresa, serie y
 * ejercicio. Rust reserva el número de verdad al emitir. Rescatado de fase-2.
 */
import type { NextNumberPreview } from "../types";

export function numberProposal(
  preview: NextNumberPreview | null,
  scope: { companyId?: string; series: string; fiscalYear: number },
): string | null {
  // Una vista previa de otra empresa, serie o ejercicio (aún sin refrescar) anunciaría un número falso.
  if (
    !preview ||
    preview.company_id !== scope.companyId ||
    preview.series !== scope.series ||
    preview.fiscal_year !== scope.fiscalYear ||
    !Number.isSafeInteger(preview.next_number) ||
    preview.next_number <= 0
  )
    return null;
  // El formato (separador, ceros, año) lo decide Rust: el mismo texto irá al XML y al PDF.
  return preview.preview || null;
}

/** Serie que queda elegida tras recargar: la anterior, si no la predeterminada y, si no, la primera. */
export function preferredSeries<T extends { id: string; is_default: boolean }>(rows: T[], selectedId?: string): T | null {
  return rows.find((item) => item.id === selectedId) ?? rows.find((item) => item.is_default) ?? rows[0] ?? null;
}

/** Número visible de una factura: el `num_serie` guardado al emitir, o null si aún es borrador. */
export function invoiceNumber(invoice: { series: string; number?: number | null; num_serie?: string | null }): string | null {
  if (invoice.number == null || invoice.number <= 0) return null;
  return invoice.num_serie || `${invoice.series}-${invoice.number}`;
}
