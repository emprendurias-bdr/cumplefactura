/** Cliente de un documento o plantilla: «Sin cliente» y los clientes guardados. */
import { t } from "../i18n/es";
import type { Customer } from "../types";
import { Field, Select } from "../ui/Field";

type Props = { customers: Customer[]; value: string; onChange: (id: string) => void; disabled?: boolean };

export function CustomerSelect({ customers, value, onChange, disabled }: Props) {
  return (
    <Field label={t("facturas.cliente")}>
      <Select value={value} disabled={disabled} onChange={(e) => onChange(e.target.value)}>
        <option value="">{t("editor.sinCliente")}</option>
        {customers.map((item) => <option key={item.id} value={item.id}>{item.display_name}</option>)}
      </Select>
    </Field>
  );
}
