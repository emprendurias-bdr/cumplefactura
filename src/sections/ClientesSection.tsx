/**
 * Clientes: lista (Nombre · NIF · Tipo · Municipio · ⋯) con búsqueda y formulario en panel
 * lateral de 420 px (`#/clientes/nuevo` o `#/clientes/:id`). Con el panel abierto, la acción
 * principal es «Guardar cliente»; si no, «Nuevo cliente».
 */
import { useState } from "react";
import { t } from "../i18n/es";
import { fold } from "../lib/format";
import { href, isNew } from "../lib/routes";
import { go } from "../shell/useRoute";
import type { Customer, CustomerForm } from "../types";
import { DataTable } from "../ui/DataTable";
import { EmptyState } from "../ui/EmptyState";
import { Field, Input, Select } from "../ui/Field";
import { Accent, Hero } from "../ui/Hero";
import type { Ctx } from "./ctx";
import { NewRecordLink, SidePanelForm, useRouteRecord } from "./SidePanelForm";

type TextKey = Exclude<keyof CustomerForm, "kind" | "id_type">;
const FIELDS: { key: TextKey; mono?: boolean; wide?: boolean; upper?: boolean }[] = [
  { key: "display_name" },
  { key: "tax_id", mono: true, upper: true },
  { key: "address", wide: true },
  { key: "postal_code", mono: true },
  { key: "municipality" },
  { key: "province" },
  { key: "country_code", mono: true, upper: true },
];
const KINDS = ["Business", "Individual", "PublicAdministration"] as const;
/** N2: "" = NIF español; el resto, claves L7 de `IDOtro` para clientes extranjeros. */
const ID_TYPES = ["", "02", "03", "04", "05", "06", "07"] as const;
const LIST = href({ section: "clientes" });
const NEW = href({ section: "clientes", id: "nuevo" });

export function ClientesSection({ m, route }: Ctx) {
  const [query, setQuery] = useState("");
  const editing = useRouteRecord(route.id, m.customers.length, m.newCustomerForm, m.selectCustomer);

  const rows = m.customers.filter((item) => fold(`${item.display_name} ${item.tax_id} ${item.municipality}`).includes(fold(query)));
  const open = (item: Customer) => go(href({ section: "clientes", id: item.id }));

  return (
    <>
      <Hero
        plain
        title={<>{t("facturas.tus")} <Accent>{t("clientes.clientes")}</Accent></>}
        primary={<NewRecordLink editing={editing} href={NEW}>{t("acciones.nuevoCliente")}</NewRecordLink>}
      />
      <div className={editing ? "cf-split" : undefined}>
        <div className="cf-stack">
          <label className="bdr-search cf-filters__search">
            <span className="cf-sr">{t("clientes.buscar")}</span>
            <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder={t("clientes.buscarPlaceholder")} />
          </label>
          {m.customers.length === 0 ? (
            <EmptyState text={t("clientes.vacio")} action={editing ? undefined : <a className="bdr-btn bdr-btn--secondary" href={NEW}>{t("acciones.nuevoCliente")}</a>} />
          ) : (
            <DataTable
              label={t("nav.clientes")}
              rows={rows}
              rowKey={(row) => row.id}
              onOpen={open}
              rowActions={(row) => [
                { label: t("comun.editar"), onSelect: () => open(row) },
                { label: t("clientes.facturar"), onSelect: () => { m.selectCustomer(row.id); go(href({ section: "facturas", id: "nueva" })); } },
              ]}
              columns={[
                { key: "nombre", header: t("clientes.f.display_name"), cell: (row) => row.display_name },
                { key: "nif", header: t("clientes.f.tax_id"), cell: (row) => <span className="m">{row.tax_id}</span> },
                { key: "tipo", header: t("clientes.tipo"), cell: (row) => t(`clientes.kind.${KINDS.includes(row.kind as (typeof KINDS)[number]) ? (row.kind as (typeof KINDS)[number]) : "Business"}`) },
                { key: "municipio", header: t("clientes.f.municipality"), cell: (row) => row.municipality },
              ]}
            />
          )}
        </div>
        {editing ? (
          <SidePanelForm title={m.customer && !isNew(route.id) ? m.customer.display_name : t("acciones.nuevoCliente")} save={m.saveCustomer} back={LIST} submit={t("clientes.guardar")}>
            {FIELDS.slice(0, 2).map((field) => (
              <Field key={field.key} label={t(`clientes.f.${field.key}`)}>
                <Input required mono={field.mono} value={m.customerForm[field.key]} onChange={(e) => m.updateCustomerForm(field.key, field.upper ? e.target.value.toUpperCase() : e.target.value)} />
              </Field>
            ))}
            <Field label={t("clientes.tipo")}>
              <Select value={m.customerForm.kind} onChange={(e) => m.updateCustomerForm("kind", e.target.value)}>
                {KINDS.map((kind) => <option key={kind} value={kind}>{t(`clientes.kind.${kind}`)}</option>)}
              </Select>
            </Field>
            {FIELDS.slice(2).map((field) => (
              <Field key={field.key} label={t(`clientes.f.${field.key}`)} wide={field.wide}>
                <Input required mono={field.mono} value={m.customerForm[field.key]} onChange={(e) => m.updateCustomerForm(field.key, field.upper ? e.target.value.toUpperCase() : e.target.value)} />
              </Field>
            ))}
            <Field label={t("clientes.f.id_type")} help={t("clientes.idTypeAyuda")} wide>
              <Select value={m.customerForm.id_type ?? ""} onChange={(e) => m.updateCustomerForm("id_type", e.target.value)}>
                {ID_TYPES.map((code) => <option key={code} value={code}>{t(`clientes.idType.${code || "nif"}`)}</option>)}
              </Select>
            </Field>
          </SidePanelForm>
        ) : null}
      </div>
    </>
  );
}
