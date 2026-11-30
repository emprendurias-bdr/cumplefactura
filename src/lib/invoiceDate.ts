/**
 * Fechas `dd/mm/aaaa` (design.md §8). Se usa la fecha civil que escribe Rust, no la zona
 * horaria del equipo: `2026-10-26T23:30:00-03:00` es el 26/10/2026. Rescatado de fase-2.
 */
function civil(iso: string): string {
  const [y, m, d] = iso.split("-").map(Number);
  const probe = new Date(Date.UTC(y, m - 1, d));
  if (probe.getUTCFullYear() !== y || probe.getUTCMonth() !== m - 1 || probe.getUTCDate() !== d) return "—";
  return `${String(d).padStart(2, "0")}/${String(m).padStart(2, "0")}/${y}`;
}

/** Marca de tiempo RFC 3339 de Rust → `dd/mm/aaaa`; nunca inventa una fecha. */
export function invoiceDate(value?: string | null): string {
  if (typeof value !== "string") return "—";
  const match = /^(\d{4}-\d{2}-\d{2})T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})$/.exec(value);
  return match ? civil(match[1]) : "—";
}

/** Fecha ISO `AAAA-MM-DD` (documentos, recurrentes) → `dd/mm/aaaa`. */
export function isoDate(value?: string | null): string {
  if (typeof value !== "string" || !/^\d{4}-\d{2}-\d{2}$/.test(value)) return "—";
  return civil(value);
}

/** Hora `hh:mm` de una marca de tiempo, para el registro de actividad. */
export function timeOf(value?: string | null): string {
  // Se lee la hora escrita por Rust, sin pasar por `Date`: la zona del equipo no la desplaza.
  const match = typeof value === "string" ? /T(\d{2}:\d{2})/.exec(value) : null;
  return match ? match[1] : "";
}

/** Hora local «HH:MM:SS» de un instante (ms desde epoch). */
export function clockTime(ms: number): string {
  return new Date(ms).toLocaleTimeString("es-ES", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
}

/**
 * Ahora en hora local con desfase, RFC 3339 sin fracciones (`2026-11-29T00:30:00+01:00`), igual que
 * `chrono::Local::now().to_rfc3339_opts(SecondsFormat::Secs, false)`. `toISOString()` va en UTC y,
 * cerca de medianoche, la fecha de expedición caería en el día anterior.
 */
export function localRfc3339(now = new Date()): string {
  // `trunc`: las horas del desfase salen de `abs / 60`, que no es entero en husos de media hora.
  const pad = (n: number) => String(Math.trunc(n)).padStart(2, "0");
  const offset = -now.getTimezoneOffset();
  const abs = Math.abs(offset);
  return (
    `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}` +
    `T${pad(now.getHours())}:${pad(now.getMinutes())}:${pad(now.getSeconds())}` +
    `${offset < 0 ? "-" : "+"}${pad(abs / 60)}:${pad(abs % 60)}`
  );
}

/**
 * Hoy `AAAA-MM-DD` en la hora local del equipo, la misma de `issued_at` y de Rust (`Local`): Orden
 * HAC/1177/2024 art. 7.e y Diseño de registro (`FechaHoraHusoGenRegistro`, huso del sistema).
 */
export function todayIso(now = new Date()): string {
  return localRfc3339(now).slice(0, 10);
}

/** Ejercicio en curso: el año de `todayIso`, el mismo reloj que la fecha de expedición. */
export function currentYear(now = new Date()): number {
  return Number(todayIso(now).slice(0, 4));
}
