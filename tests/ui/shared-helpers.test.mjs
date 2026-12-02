// Ayudas compartidas del editor (lote C): desglose, línea pendiente de precio, base de línea, abono
// de la rectificativa y ejercicio en curso. Cada una sustituye a copias que debían dar lo mismo.
import test from "node:test";
import assert from "node:assert/strict";
import {
  ABONO,
  ABONO_TOTALS,
  baseName,
  editorTotals,
  eurosToCents,
  exportPaths,
  fold,
  invoiceToLines,
  isPricePending,
  lineBaseCents,
  newInvoiceLine,
  parentDir,
  renewedPath,
  totalsRows,
} from "../../src/lib/format.ts";
import { clockTime, currentYear, todayIso } from "../../src/lib/invoiceDate.ts";
import { preferredSeries } from "../../src/lib/numberProposal.ts";

const line = (euros, extra = {}) => ({ ...newInvoiceLine(), unit_price_euros: euros, ...extra });

test("totalsRows: base, IVA, recargo solo si lo hay e IRPF en negativo", () => {
  // Editor: `tax_cents` de editorTotals ya es solo IVA.
  const totals = editorTotals([line("100", { withholding_rate_percent: "15" }), line("50", { surcharge_rate_percent: "5,2" })]);
  assert.deepEqual(totalsRows({ ...totals, vat_cents: totals.tax_cents }), [
    { label: "Base imponible", cents: 15_000 },
    { label: "IVA", cents: 3_150 },
    { label: "Recargo de equivalencia", cents: 260 },
    { label: "Retención IRPF", cents: -1_500 },
  ]);
  // Sin recargo no hay fila de recargo.
  const rows = totalsRows({ taxable_base_cents: 10_000, vat_cents: 2_100, surcharge_cents: 0, withholding_cents: 0 });
  assert.deepEqual(rows.map((row) => row.cents), [10_000, 2_100, -0]);
});

test("isPricePending coincide con la regla que pintaba LinesEditor", () => {
  const before = (l) => Boolean(l.price_pending) && !(eurosToCents(l.unit_price_euros) > 0);
  for (const l of [line("0", { price_pending: true }), line("0,01", { price_pending: true }), line("abc", { price_pending: true }), line("0"), line("12")])
    assert.equal(isPricePending(l), before(l), JSON.stringify(l));
});

test("lineBaseCents: base de línea con descuento y cantidad, igual que editorTotals", () => {
  for (const [l, cents] of [
    [line("0,50"), 50],
    [line("100", { discount_rate_percent: "10", quantity: "3" }), 27_000],
    [line("33,33", { discount_rate_percent: "12,5", quantity: "7" }), 20_415],
  ]) {
    assert.equal(lineBaseCents(l), cents);
    assert.equal(editorTotals([l]).taxable_base_cents, cents);
  }
  const [fromRust] = invoiceToLines({ lines: [{ description: "X", quantity: 2, unit_price_cents: 1_999, tax_rate_basis_points: 2100, discount_rate_basis_points: 500 }] });
  assert.equal(lineBaseCents(fromRust), 3_798);
});

test("abono fijo de la rectificativa: −10,00 € + 21 % = −12,10 €, una sola constante", () => {
  assert.deepEqual(ABONO, { unit_price_cents: -1000, tax_rate_basis_points: 2100 });
  assert.deepEqual(ABONO_TOTALS, { base: -1000, iva: -210, total: -1210 });
});

test("currentYear es el año de todayIso (el reloj de la fecha de expedición)", () => {
  const nochevieja = new Date(2026, 11, 31, 23, 59, 30);
  assert.equal(currentYear(nochevieja), 2026);
  assert.equal(currentYear(), Number(todayIso().slice(0, 4)));
});

test("clockTime sigue dando HH:MM:SS en hora local", () => {
  assert.equal(clockTime(new Date(2026, 10, 20, 10, 0, 5).getTime()), "10:00:05");
  assert.match(clockTime(Date.now()), /^\d{2}:\d{2}:\d{2}$/);
});

test("preferredSeries: la elegida, si no la predeterminada y, si no, la primera", () => {
  const rows = [{ id: "a", is_default: false }, { id: "b", is_default: true }, { id: "c", is_default: false }];
  assert.equal(preferredSeries(rows, "c")?.id, "c");
  assert.equal(preferredSeries(rows, "borrada")?.id, "b");
  assert.equal(preferredSeries(rows)?.id, "b");
  assert.equal(preferredSeries([{ id: "x", is_default: false }])?.id, "x");
  assert.equal(preferredSeries([], "a"), null);
});

test("baseName y fold", () => {
  assert.equal(baseName("C:\\datos\\copias\\cf.sqlite3"), "cf.sqlite3");
  assert.equal(baseName("/home/ana/exports/"), "exports");
  assert.equal(baseName(""), "");
  assert.equal(fold("Álava CAFÉ"), "alava cafe");
});

test("export paths: same folder, new name on every use", () => {
  assert.equal(parentDir("C:\\a\\b.pdf"), "C:\\a");
  assert.equal(parentDir("b.pdf"), "");
  const renewed = renewedPath("C:\\a\\x.pdf", "pdf");
  assert.ok(renewed.startsWith("C:\\a\\cumplefactura-factura-"));
  assert.ok(renewed.endsWith(".pdf"));
  const first = exportPaths("C:\\a").pdf;
  const t0 = Date.now();
  while (Date.now() === t0) {}
  assert.notEqual(exportPaths("C:\\a").pdf, first);
});
