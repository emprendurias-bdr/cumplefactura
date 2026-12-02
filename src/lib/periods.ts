/**
 * Claves de periodo de las recurrentes (ESPEC §3.6): `2026-11` mensual, `2026-T4` trimestral,
 * `2026` anual. Aquí solo se calculan y se nombran para mostrarlas; la idempotencia la hace Rust.
 */
import { t } from "../i18n/es.ts"; // con extensión: lo importan los tests de node
import type { Frequency } from "../types";

/** Fecha ISO → clave de su periodo. */
export function periodKey(isoDate: string, frequency: Frequency): string {
  const [year, month] = isoDate.split("-").map(Number);
  if (frequency === "yearly") return String(year);
  if (frequency === "quarterly") return `${year}-T${Math.ceil(month / 3)}`;
  return `${year}-${String(month).padStart(2, "0")}`;
}

/** Clave → texto: «noviembre de 2026», «4.º trimestre de 2026», «2026». */
export function periodLabel(key: string | null | undefined): string {
  if (!key) return "—";
  const quarter = /^(\d{4})-T([1-4])$/.exec(key);
  if (quarter) return t("periodo.trimestre", { n: quarter[2], anio: quarter[1] });
  const month = /^(\d{4})-(\d{2})$/.exec(key);
  if (month && Number(month[2]) >= 1 && Number(month[2]) <= 12) {
    const mes = new Date(Date.UTC(Number(month[1]), Number(month[2]) - 1, 1)).toLocaleDateString("es-ES", { month: "long", timeZone: "UTC" });
    return t("periodo.mes", { mes, anio: month[1] });
  }
  return /^\d{4}$/.test(key) ? key : "—";
}

/** D3: «Recurrente · Cuota web · noviembre de 2026»; null si la factura no viene de una plantilla. */
export function recurringOrigin(label: string | null | undefined, key: string | null | undefined): string | null {
  if (!label) return null;
  const origin = `${t("origen.recurrente")} · ${label}`;
  return key ? `${origin} · ${periodLabel(key)}` : origin;
}

/** Día del periodo válido en todos los meses (1–28), como exige la especificación. */
export function isValidDay(day: number): boolean {
  return Number.isInteger(day) && day >= 1 && day <= 28;
}

/** Libro registro (X1): trimestre `1`–`4` del año → rango ISO `[desde, hasta]`, ambos incluidos. */
export function quarterRange(year: number, quarter: number): [string, string] {
  const first = (quarter - 1) * 3 + 1;
  const lastDay = new Date(Date.UTC(year, first + 2, 0)).getUTCDate();
  const pad = (n: number) => String(n).padStart(2, "0");
  return [`${year}-${pad(first)}-01`, `${year}-${pad(first + 2)}-${pad(lastDay)}`];
}
