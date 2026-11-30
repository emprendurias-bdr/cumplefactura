/**
 * Datos de ejemplo del primer arranque (solo en desarrollo, D4): rellenan los formularios y no se
 * guarda nada hasta que la persona pulsa Guardar.
 */
import type { CompanyForm, CustomerForm, ProductForm } from "../types";

/** Letra de control de un DNI: Rust la comprueba, así que los NIF ficticios la llevan bien. */
const dniLetter = (digits: string) => "TRWAGMYFPDXBNJZSQVHLCKE"[Number(digits) % 23];

export function demoForms(defaultSeries: string): { company: CompanyForm; customer: CustomerForm; product: ProductForm } {
  // NIF distintos en cada uso: una segunda prueba no choca con la empresa de la anterior.
  const stamp = String(Date.now() % 100_000_000).padStart(8, "0");
  const customerDigits = `${stamp.slice(1)}1`;
  return {
    company: {
      legal_name: "Demo CumpleFactura SL",
      tax_id: `${stamp}${dniLetter(stamp)}`,
      address: "Calle Fiscal 1",
      postal_code: "28001",
      municipality: "Madrid",
      province: "Madrid",
      country_code: "ES",
      default_series: defaultSeries,
    },
    customer: {
      display_name: "Cliente Demo",
      tax_id: `${customerDigits}${dniLetter(customerDigits)}`,
      kind: "Business",
      address: "Calle Cliente 2",
      postal_code: "28002",
      municipality: "Madrid",
      province: "Madrid",
      country_code: "ES",
      id_type: "",
    },
    product: {
      sku: "SVC-DEMO",
      name: "Servicio mensual",
      description: "Servicio mensual de mantenimiento",
      kind: "Service",
      unit_price_euros: "250",
      tax_rate_percent: "21",
      withholding_rate_percent: "15",
      discount_rate_percent: "10",
      active: true,
    },
  };
}
