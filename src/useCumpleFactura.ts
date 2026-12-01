/**
 * Estado y acciones del núcleo de facturación: empresas, clientes, productos, series, facturas,
 * ajustes y copias. Las pantallas solo pintan lo que devuelve este hook; aquí (y en los otros
 * hooks de dominio: useVerifactu, useDocuments, useRecurring) viven las llamadas a Rust.
 *
 * Patrón: `action(mensajeOk, llamada, alTerminar)` (`lib/action.ts`) devuelve un manejador que llama
 * a Rust, avisa con un toast y ejecuta `alTerminar`. Nada se guarda en localStorage salvo apariencia.
 * Las exportaciones y copias viven en `useExports`, compuesto aquí: las pantallas las ven en `m`.
 *
 * Editor (R2): un borrador se abre con `invoice_get` (también los de recurrentes y conversiones) y
 * se guarda con `invoice_draft_update`. Editar marca `dirty`: emitir exige el borrador guardado sin
 * cambios pendientes y sin líneas «pendiente de precio» a 0 € (D8). `detail` es la última ficha
 * leída con `invoice_get` (líneas, desglose, observaciones, cobros, origen recurrente).
 */
import { invoke } from "@tauri-apps/api/core";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { type Dispatch, type SetStateAction, useEffect, useRef, useState } from "react";
import { errorText, t } from "./i18n/es";
import { action, need } from "./lib/action";
import { demoForms } from "./lib/demo";
import {
  ABONO,
  companyToForm,
  customerToForm,
  DEFAULT_INVOICE_SERIES,
  emptyCompanyForm,
  emptyCustomerForm,
  emptyFilterForm,
  emptyProductForm,
  eurosToCents,
  exportPaths,
  filtersToInput,
  invoiceToLines,
  isInvoiceLineReady,
  lineToInput,
  listPagination,
  newInvoiceLine,
  pendingPriceLines,
  percentToBasisPoints,
  productToForm,
  productToInvoiceLine,
  renewedPath,
  resolvedSeriesCode,
} from "./lib/format";
import { currentYear, localRfc3339 } from "./lib/invoiceDate";
import { invoiceNumber, numberProposal, preferredSeries } from "./lib/numberProposal";
import type {
  AppDefaults,
  AppSettings,
  AuditSummary,
  CertificatePasswordMode,
  Company,
  CompanyForm,
  Customer,
  CustomerForm,
  FiscalChainVerification,
  FiscalRecordSummary,
  Invoice,
  InvoiceDetail,
  InvoiceFilterForm,
  InvoiceLineForm,
  InvoiceSeriesConfig,
  InvoiceSummary,
  IssuedInvoice,
  NextNumberPreview,
  PathKey,
  Product,
  ProductForm,
  RectificationAdvice,
  SendingEnvironment,
  SeriesForm,
} from "./types";
import { effectiveEndpoint } from "./types";
import { toast } from "./ui/Toast";
import { useExports } from "./useExports";

type Pages = { invoice: number; audit: number; fiscal: number };

/** Setter de un campo de un formulario guardado en estado. */
function patcher<F>(set: Dispatch<SetStateAction<F>>) {
  return <K extends keyof F>(field: K, value: F[K]) => set((current) => ({ ...current, [field]: value }));
}

/** Elige la fila `id` y carga su formulario; `undefined` si ya no está en la lista. */
function pickRow<T extends { id: string }, F>(rows: T[], id: string, set: (row: T) => void, setForm: (form: F) => void, toForm: (row: T) => F) {
  const found = rows.find((item) => item.id === id);
  if (found) {
    set(found);
    setForm(toForm(found));
  }
  return found;
}

export function useCumpleFactura() {
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [demoSeedEnabled, setDemoSeedEnabled] = useState(false);

  // Entidades activas y sus formularios
  const [company, setCompany] = useState<Company | null>(null);
  const [customer, setCustomer] = useState<Customer | null>(null);
  const [product, setProduct] = useState<Product | null>(null);
  const [companyForm, setCompanyForm] = useState<CompanyForm>(emptyCompanyForm());
  const [customerForm, setCustomerForm] = useState<CustomerForm>(emptyCustomerForm());
  const [productForm, setProductForm] = useState<ProductForm>(emptyProductForm());

  // Listados y verificación de cadena
  const [companies, setCompanies] = useState<Company[]>([]);
  const [customers, setCustomers] = useState<Customer[]>([]);
  const [products, setProducts] = useState<Product[]>([]);
  const [invoices, setInvoices] = useState<InvoiceSummary[]>([]);
  const [audit, setAudit] = useState<AuditSummary[]>([]);
  const [fiscalRecords, setFiscalRecords] = useState<FiscalRecordSummary[]>([]);
  const [progressRecords, setProgressRecords] = useState<FiscalRecordSummary[]>([]);
  const [fiscalChain, setFiscalChain] = useState<FiscalChainVerification | null>(null);
  const [filters, setFilters] = useState<InvoiceFilterForm>(emptyFilterForm());
  const [pages, setPages] = useState<Pages>({ invoice: 0, audit: 0, fiscal: 0 });

  // Series y editor de factura
  const [seriesConfigs, setSeriesConfigs] = useState<InvoiceSeriesConfig[]>([]);
  const [selectedSeries, setSelectedSeries] = useState<InvoiceSeriesConfig | null>(null);
  const [seriesForm, setSeriesForm] = useState<SeriesForm>({
    label: "General",
    series_code: DEFAULT_INVOICE_SERIES,
    fiscal_year: currentYear(),
    include_year: false,
    separator: "-",
    padding: 3,
    next_number: 1,
  });
  const [invoiceLines, setInvoiceLines] = useState<InvoiceLineForm[]>([newInvoiceLine()]);
  const [draft, setDraft] = useState<Invoice | null>(null);
  /** Hay cambios en el editor que aún no están en el borrador guardado. */
  const [dirty, setDirty] = useState(false);
  const [notes, setNotesState] = useState("");
  const [issued, setIssued] = useState<IssuedInvoice | null>(null);
  const [detail, setDetail] = useState<InvoiceDetail | null>(null);
  const [detailLoading, setDetailLoading] = useState(false);
  const [nextNumber, setNextNumber] = useState(1);
  const [numberPreview, setNumberPreview] = useState<NextNumberPreview | null>(null);
  const [rectificationScenario, setRectificationScenario] = useState("Other");
  const [rectificationReplacesFull, setRectificationReplacesFull] = useState(false);
  const [rectificationReason, setRectificationReason] = useState("R4");
  const [rectificationMethod, setRectificationMethod] = useState("I");
  const [rectificationAdvice, setRectificationAdvice] = useState<RectificationAdvice | null>(null);

  // Ajustes y rutas de exportación
  const [appDefaults, setAppDefaults] = useState<AppDefaults | null>(null);
  const [appSettings, setAppSettings] = useState<AppSettings | null>(null);
  const [exportDir, setExportDir] = useState("");
  const [defaultTerritoryFlags, setDefaultTerritoryFlags] = useState<string[]>(["CommonTerritory", "VeriFactu"]);
  const [endpointName, setEndpointName] = useState("SistemaVerifactuPruebas");
  const [passwordMode, setPasswordMode] = useState<CertificatePasswordMode>("session");
  const [aeatSendingEnabled, setAeatSendingEnabled] = useState(false);
  const [paths, setPaths] = useState<Record<PathKey, string>>(exportPaths(""));

  // Derivados
  const invoiceLinesReady = invoiceLines.length > 0 && invoiceLines.every(isInvoiceLineReady);
  const pricePending = pendingPriceLines(invoiceLines);
  const canDraft = Boolean(company && customer && invoiceLinesReady);
  const canIssue = Boolean(draft && !dirty && invoiceLinesReady && pricePending === 0);
  const fiscalYear = seriesForm.fiscal_year || currentYear();
  const activeSeries = selectedSeries?.resolved_series ?? company?.default_series ?? DEFAULT_INVOICE_SERIES;
  const proposedNumber = numberProposal(numberPreview, { companyId: company?.id, series: activeSeries, fiscalYear });
  const onboardingSteps = [
    { key: "empresa", ok: Boolean(company) },
    { key: "fiscalidad", ok: defaultTerritoryFlags.length > 0 },
    { key: "serie", ok: Boolean(selectedSeries) },
    { key: "certificado", ok: Boolean(exportDir.trim()) },
  ] as const;
  const onboardingReady = onboardingSteps.every((step) => step.ok);

  useEffect(() => {
    void loadDefaults();
  }, []);

  /* --- Formularios y diálogos nativos --- */

  const updateCompanyForm: (field: keyof CompanyForm, value: string) => void = patcher(setCompanyForm);
  const updateCustomerForm: (field: keyof CustomerForm, value: string) => void = patcher(setCustomerForm);
  const updateProductForm = patcher(setProductForm);
  const updateSeriesForm = patcher(setSeriesForm);
  const applySeriesPreset = (preset: Partial<SeriesForm>) => setSeriesForm((current) => ({ ...current, ...preset }));
  const setPath: (key: PathKey, value: string) => void = patcher(setPaths);
  const pathsRef = useRef(paths);
  pathsRef.current = paths;
  // Rust nunca sobrescribe: cada exportación se lleva su ruta y deja otra nueva, también si falla.
  function takePath(key: PathKey) {
    const used = pathsRef.current[key];
    const next = renewedPath(used, key);
    pathsRef.current = { ...pathsRef.current, [key]: next };
    setPath(key, next);
    return used;
  }

  function applyExportDir(dir: string) {
    if (!dir.trim()) return;
    setPaths((current) => ({ ...exportPaths(dir), restore: current.restore }));
  }

  async function pickExportDirectory() {
    const selected = await openDialog({ title: t("dialogo.carpeta"), directory: true, multiple: false, defaultPath: exportDir || appDefaults?.export_dir });
    if (typeof selected !== "string") return;
    setExportDir(selected);
    applyExportDir(selected);
  }

  /** Diálogo nativo de guardado para la ruta `key`. */
  async function pickSavePath(title: string, key: PathKey, extensions: string[]) {
    const selected = await saveDialog({
      title,
      defaultPath: paths[key] || exportDir || appDefaults?.export_dir,
      filters: [{ name: title, extensions }],
      canCreateDirectories: true,
    });
    if (typeof selected === "string") setPath(key, selected);
  }

  function toggleTerritoryFlag(flag: string, checked: boolean) {
    setDefaultTerritoryFlags((current) => {
      const next = checked ? [...new Set([...current, flag])] : current.filter((item) => item !== flag);
      return next.length > 0 ? next : current;
    });
  }

  /** Otra empresa: el borrador del editor deja de valer. */
  function resetInvoiceFlow() {
    setDraft(null);
    setIssued(null);
    setDirty(false);
  }

  /** Un cambio en el editor: hay que guardar el borrador otra vez antes de emitir. */
  function touch() {
    setIssued(null);
    setDirty(true);
  }

  /** Editor en blanco (al salir de un borrador abierto con «Editar» y tras emitir). */
  function newInvoice() {
    setDraft(null);
    setDirty(false);
    setNotesState("");
    setInvoiceLines([newInvoiceLine()]);
  }

  const setNotes = (value: string) => {
    touch();
    setNotesState(value);
  };

  function newCompanyForm() {
    setCompany(null);
    setCompanyForm(emptyCompanyForm());
    setProducts([]);
    resetInvoiceFlow();
  }

  function newCustomerForm() {
    setCustomer(null);
    setCustomerForm(emptyCustomerForm());
  }

  function newProductForm() {
    setProduct(null);
    setProductForm(emptyProductForm());
  }

  /** Rellena los formularios con datos de ejemplo (no guarda nada hasta que pulses Guardar). Solo en desarrollo (D4). */
  function fillDemoData() {
    const demo = demoForms(resolvedSeriesCode(seriesForm.series_code, fiscalYear, seriesForm.include_year));
    setDemoSeedEnabled(true);
    setCompanyForm(demo.company);
    setCustomerForm(demo.customer);
    setProductForm(demo.product);
  }

  function selectCompany(companyId: string) {
    const selected = pickRow(companies, companyId, setCompany, setCompanyForm, companyToForm);
    if (!selected) return;
    resetInvoiceFlow();
    void loadSeries(selected);
    void loadProducts(selected.id);
  }

  function selectCustomer(customerId: string) {
    if (pickRow(customers, customerId, setCustomer, setCustomerForm, customerToForm)) touch();
  }

  function selectProduct(productId: string) {
    pickRow(products, productId, setProduct, setProductForm, productToForm);
  }

  /* --- Editor de factura --- */

  function editLines(change: (current: InvoiceLineForm[]) => InvoiceLineForm[]) {
    touch();
    setInvoiceLines(change);
  }

  const productToFirstLine = (item: Product) =>
    editLines((current) => [productToInvoiceLine(item, current[0]?.id ?? newInvoiceLine().id), ...current.slice(1)]);
  const updateInvoiceLine = (id: string, field: keyof InvoiceLineForm, value: string) =>
    editLines((current) => current.map((line) => (line.id === id ? { ...line, [field]: value } : line)));
  const addInvoiceLine = (line?: InvoiceLineForm) => editLines((current) => [...current, line ?? newInvoiceLine()]);
  const removeInvoiceLine = (id: string) => editLines((current) => (current.length === 1 ? current : current.filter((line) => line.id !== id)));

  /** Pone en el editor un borrador guardado (de esta pantalla, de un recurrente o de una conversión). */
  function openDraft(invoice: InvoiceDetail) {
    pickRow(customers, invoice.customer_id ?? "", setCustomer, setCustomerForm, customerToForm);
    const series = seriesConfigs.find((item) => item.resolved_series === invoice.series);
    if (series) setSelectedSeries(series);
    setInvoiceLines(invoiceToLines(invoice));
    setNotesState(invoice.notes);
    setIssued(null);
    setDraft(invoice);
    setDirty(false);
  }

  /** Ficha completa de cualquier factura (`invoice_get`); `null` si no existe. */
  async function loadDetail(invoiceId: string) {
    setDetailLoading(true);
    try {
      const found = await invoke<InvoiceDetail>("invoice_get", { invoiceId });
      setDetail(found);
      return found;
    } catch (error) {
      setDetail(null);
      toast(errorText(error), "err");
      return null;
    } finally {
      setDetailLoading(false);
    }
  }

  /** «Editar borrador»: lee el borrador de Rust y lo abre en el editor (si sigue siendo borrador). */
  async function loadDraft(invoiceId: string) {
    const found = await loadDetail(invoiceId);
    if (found?.status === "Draft") openDraft(found);
  }

  async function selectInvoiceSeries(seriesId: string) {
    const series = seriesConfigs.find((item) => item.id === seriesId);
    if (!series || !company) return;
    touch();
    setSelectedSeries(series);
    updateSeriesForm("fiscal_year", series.fiscal_year);
    await previewNextNumber(company, series.resolved_series, series.fiscal_year);
  }

  /** Borrador `invoice_draft_create`/`invoice_issue` con las líneas del editor. */
  function draftInput() {
    const owner = need(company, t("error.sinEmpresa"));
    const client = need(customer, t("error.sinCliente"));
    if (!invoiceLinesReady) throw new Error(t("error.lineasIncompletas"));
    return {
      company_id: owner.id,
      customer_id: client.id,
      fiscal_year: fiscalYear,
      series: activeSeries,
      number: null,
      kind: "Complete",
      territory_flags: defaultTerritoryFlags,
      rectifies_invoice_id: null,
      rectification_reason_code: null,
      rectification_method: null,
      lines: invoiceLines.map(lineToInput),
      notes,
    };
  }

  /** `draftId`: el borrador que se emite (albaranes de una recapitulativa pasan a facturados con él). */
  function issueWith(draftData: ReturnType<typeof draftInput> | Record<string, unknown>, draftId: string | null = null) {
    return invoke<IssuedInvoice>("invoice_issue", {
      draftId,
      input: {
        draft: draftData,
        // El contrato exige el campo, pero Rust lo sustituye por el que reserva en la misma transacción.
        number: nextNumber,
        issued_at: localRfc3339(),
        actor: "local-user",
        previous_audit_hash: null,
      },
    });
  }

  /** Tras emitir, el editor queda limpio: el mismo borrador no se puede volver a emitir. */
  async function afterIssue(result: IssuedInvoice) {
    setIssued(result);
    newInvoice();
    // Se adelanta ya: la vista previa de Rust llega después, con `refreshData`.
    setNextNumber((result.invoice.number ?? nextNumber) + 1);
    await refreshData();
  }

  /* --- Datos desde SQLite --- */

  // Filtros y página van por parámetro: quien llama acaba de cambiarlos con setState y este render
  // aún ve los anteriores.
  async function refreshData(filterForm = filters, pageState = pages) {
    setLoading(true);
    try {
      const [companyRows, customerRows, invoiceRows, auditRows, fiscalRows, allRecords, chainResult] = await Promise.all([
        invoke<Company[]>("company_list"),
        invoke<Customer[]>("customer_list"),
        invoke<InvoiceSummary[]>("invoice_list", { filters: filtersToInput(filterForm), pagination: listPagination(pageState.invoice) }),
        invoke<AuditSummary[]>("audit_list", { pagination: listPagination(pageState.audit) }),
        invoke<FiscalRecordSummary[]>("fiscal_record_list", { pagination: listPagination(pageState.fiscal) }),
        // Para colorear los pasos de cada fila hace falta ver más registros que los de la página.
        invoke<FiscalRecordSummary[]>("fiscal_record_list", { pagination: { limit: 500, offset: 0 } }),
        invoke<FiscalChainVerification>("fiscal_chain_verify"),
      ]);
      setCompanies(companyRows);
      setCustomers(customerRows);
      setInvoices(invoiceRows);
      setAudit(auditRows);
      setFiscalRecords(fiscalRows);
      setProgressRecords(allRecords);
      setFiscalChain(chainResult);
      setLoadError(null);
      const selectedCompany = companyRows.find((item) => item.id === company?.id) ?? companyRows[0] ?? null;
      const selectedCustomer = customerRows.find((item) => item.id === customer?.id) ?? customerRows[0] ?? null;
      setCompany(selectedCompany);
      setCustomer(selectedCustomer);
      if (selectedCompany) setCompanyForm(companyToForm(selectedCompany));
      if (selectedCustomer) setCustomerForm(customerToForm(selectedCustomer));
      // Única carga de series y productos tras leer las empresas (al elegir otra la hace selectCompany).
      if (selectedCompany) {
        await loadSeries(selectedCompany);
        await loadProducts(selectedCompany.id);
      } else setProducts([]);
    } catch (error) {
      setLoadError(errorText(error));
    } finally {
      setLoading(false);
    }
  }

  async function changePage(list: keyof Pages, page: number) {
    const next = { ...pages, [list]: Math.max(0, page) };
    setPages(next);
    await refreshData(filters, next);
  }

  /** Busca con los filtros actuales (o los que se pasen, para la búsqueda al escribir). */
  async function searchInvoices(nextFilters: InvoiceFilterForm = filters) {
    const next = { ...pages, invoice: 0 };
    setPages(next);
    await refreshData(nextFilters, next);
  }

  function clearInvoiceFilters() {
    const empty = emptyFilterForm();
    setFilters(empty);
    void searchInvoices(empty);
  }

  async function loadProducts(companyId: string) {
    const rows = await invoke<Product[]>("product_list", { companyId });
    setProducts(rows);
    const preferred = rows.find((item) => item.id === product?.id) ?? rows[0] ?? null;
    setProduct(preferred);
    if (preferred) setProductForm(productToForm(preferred));
  }

  async function loadSeries(targetCompany: Company) {
    const rows = await invoke<InvoiceSeriesConfig[]>("company_series_list", { companyId: targetCompany.id, fiscalYear });
    setSeriesConfigs(rows);
    const preferred = preferredSeries(rows, selectedSeries?.id);
    setSelectedSeries(preferred);
    if (preferred) {
      setSeriesForm({
        label: preferred.label,
        series_code: preferred.series_code,
        fiscal_year: preferred.fiscal_year,
        include_year: preferred.include_year,
        separator: preferred.separator,
        padding: preferred.padding,
        next_number: preferred.next_number,
      });
      await previewNextNumber(targetCompany, preferred.resolved_series, preferred.fiscal_year);
    } else {
      await previewNextNumber(targetCompany, targetCompany.default_series, fiscalYear);
    }
  }

  /** Vista previa del siguiente número; Rust solo lo reserva al emitir. */
  async function previewNextNumber(targetCompany: Company, series = activeSeries, year = fiscalYear) {
    const preview = await invoke<NextNumberPreview>("invoice_next_number_preview", { companyId: targetCompany.id, fiscalYear: year, series });
    setNumberPreview(preview);
    setNextNumber(preview.next_number);
  }

  async function loadDefaults() {
    try {
      const [defaults, settings] = await Promise.all([invoke<AppDefaults>("app_defaults_get"), invoke<AppSettings>("app_settings_get")]);
      setAppDefaults(defaults);
      setAppSettings(settings);
      setDefaultTerritoryFlags(settings.default_territory_flags);
      setEndpointName(effectiveEndpoint(settings.verifactu_endpoint_name, "test"));
      setAeatSendingEnabled(settings.aeat_sending_enabled ?? false);
      setPasswordMode(settings.certificate_password_mode ?? "session");
      const dir = settings.export_dir || defaults.export_dir;
      setExportDir(dir);
      applyExportDir(dir);
      await refreshData();
    } catch (error) {
      setLoadError(errorText(error));
      setLoading(false);
    }
  }

  const exportsModel = useExports({ company, paths, setPath, takePath, exportDir, appDefaults, refreshData });

  /* --- Acciones con Rust --- */

  const verifyFiscalChain = action(t("ok.cadena"), () => invoke<FiscalChainVerification>("fiscal_chain_verify"), setFiscalChain);

  const configureSeries = action(
    t("ok.serie"),
    () =>
      invoke<InvoiceSeriesConfig>("company_series_configure", {
        input: { company_id: need(company, t("error.sinEmpresa")).id, ...seriesForm, fiscal_year: fiscalYear, is_default: true },
      }),
    async (config) => {
      setCompany({ ...need(company, t("error.sinEmpresa")), default_series: config.resolved_series });
      setSelectedSeries(config);
      // refreshData relee la empresa y recarga sus series y la vista previa del número.
      await refreshData();
    },
  );

  const saveCompany = action(
    company ? t("ok.empresaEditada") : t("ok.empresaCreada"),
    () => {
      const input = {
        ...companyForm,
        default_series: companyForm.default_series || resolvedSeriesCode(seriesForm.series_code, fiscalYear, seriesForm.include_year),
      };
      return company
        ? invoke<Company>("company_update", { input: { id: company.id, ...input } })
        : invoke<Company>("company_create", { input });
    },
    async (saved) => {
      setCompany(saved);
      setCompanyForm(companyToForm(saved));
      await refreshData();
    },
  );

  const saveCustomer = action(
    customer ? t("ok.clienteEditado") : t("ok.clienteCreado"),
    () => invoke<Customer>("customer_upsert", { input: { id: customer?.id ?? null, ...customerForm } }),
    async (saved) => {
      setCustomer(saved);
      setCustomerForm(customerToForm(saved));
      await refreshData();
    },
  );

  const saveProduct = action(
    t("ok.producto"),
    () => {
      const owner = need(company, t("error.sinEmpresa"));
      const withholding = percentToBasisPoints(productForm.withholding_rate_percent);
      const discount = percentToBasisPoints(productForm.discount_rate_percent);
      return invoke<Product>("product_upsert", {
        input: {
          id: product?.id ?? null,
          company_id: owner.id,
          sku: productForm.sku,
          name: productForm.name,
          description: productForm.description,
          kind: productForm.kind,
          unit_price_cents: eurosToCents(productForm.unit_price_euros),
          tax_rate_basis_points: percentToBasisPoints(productForm.tax_rate_percent),
          withholding_rate_basis_points: withholding > 0 ? withholding : null,
          discount_rate_basis_points: discount > 0 ? discount : null,
          active: productForm.active,
        },
      });
    },
    async (saved) => {
      setProduct(saved);
      setProductForm(productToForm(saved));
      await loadProducts(saved.company_id);
    },
  );

  /** Primer guardado crea el borrador; los siguientes lo reescriben (mismo id, cobros y vínculos). */
  const saveDraft = action(
    t("ok.borrador"),
    () =>
      draft
        ? invoke<Invoice>("invoice_draft_update", { id: draft.id, input: draftInput() })
        : invoke<Invoice>("invoice_draft_create", { input: draftInput() }),
    async (saved) => {
      setDraft(saved);
      setDirty(false);
      await refreshData();
    },
  );

  /** D1: logo del PDF. Rust copia la imagen (JPEG o PNG sin transparencia, ≤ 1 MB) y guarda la ruta. */
  async function pickLogo() {
    const owner = company;
    if (!owner) return;
    const selected = await openDialog({ title: t("dialogo.logo"), multiple: false, directory: false, filters: [{ name: t("dialogo.filtroImagen"), extensions: ["jpg", "jpeg", "png"] }] });
    if (typeof selected !== "string") return;
    await setLogo(owner.id, selected);
  }
  const setLogo = action(t("ok.logo"), (companyId: string, sourcePath: string) => invoke<string>("company_logo_set", { companyId, sourcePath }), () => refreshData());
  const clearLogo = action(t("ok.logoQuitado"), (companyId: string) => invoke<null>("company_logo_clear", { companyId }), () => refreshData());

  const issueInvoice = action(null, () => issueWith(draftInput(), draft?.id ?? null), afterIssue);

  const adviseRectification = action(
    null,
    () =>
      invoke<RectificationAdvice>("rectification_advice", {
        input: { scenario: rectificationScenario, method_preference: null, replaces_full_invoice: rectificationReplacesFull },
      }),
    (advice) => {
      setRectificationReason(advice.reason_code);
      setRectificationMethod(advice.method);
      setRectificationAdvice(advice);
    },
  );

  /** Rectificativa parcial enlazada a `sourceId` con el abono fijo `ABONO` (lib/format.ts). */
  const issueRectifyingInvoice = action(
    null,
    (sourceId: string) => {
      const source = need(invoices.find((item) => item.id === sourceId), t("error.sinFacturaRectificable"));
      return issueWith({
        company_id: source.company_id,
        customer_id: source.customer_id,
        // Ejercicio de hoy: la rectificativa se expide ahora, no en el año de la factura que corrige.
        fiscal_year: currentYear(),
        series: source.series,
        number: null,
        kind: "Rectifying",
        territory_flags: defaultTerritoryFlags,
        rectifies_invoice_id: source.id,
        rectification_reason_code: rectificationReason,
        rectification_method: rectificationMethod,
        lines: [
          {
            description: t("rectificativa.lineaParcial", { n: invoiceNumber(source) ?? source.series }),
            quantity: 1,
            unit_price_cents: ABONO.unit_price_cents,
            discount_rate_basis_points: null,
            tax_rate_basis_points: ABONO.tax_rate_basis_points,
            withholding_rate_basis_points: null,
          },
        ],
      });
    },
    afterIssue,
  );

  /** Entorno de envío guardado (S3): lo que muestran Verifactu y el chip, no el formulario. */
  const sendingEnvironment = appSettings?.verifactu_environment ?? "test";
  const sendingEnabled = appSettings?.aeat_sending_enabled ?? false;

  /**
   * Ajustes y primer arranque comparten el mismo guardado (`app_settings_update`).
   * El entorno se conserva; solo `setSendingEnvironment` lo cambia (producción tras confirmar).
   */
  const settingsInput = (complete?: boolean) => ({
    export_dir: exportDir,
    default_territory_flags: defaultTerritoryFlags,
    // Ya completado no vuelve a false: quitar un paso en Ajustes no devuelve al primer arranque.
    onboarding_completed: complete === true ? onboardingReady : (appSettings?.onboarding_completed ?? false) || onboardingReady,
    verifactu_endpoint_name: endpointName,
    certificate_password_mode: passwordMode,
    aeat_sending_enabled: aeatSendingEnabled,
    verifactu_environment: sendingEnvironment,
  });
  const onSettingsSaved = (saved: AppSettings) => {
    setAppSettings(saved);
    if (saved.export_dir) applyExportDir(saved.export_dir);
  };
  const saveSettings = action(
    t("ok.ajustes"),
    (complete?: boolean) => invoke<AppSettings>("app_settings_update", { input: settingsInput(complete) }),
    onSettingsSaved,
  );
  /** Cambia el entorno de envío y guarda. Producción solo llega aquí desde el diálogo de confirmación. */
  const setSendingEnvironment = action(
    t("ok.entorno"),
    (environment: SendingEnvironment) =>
      invoke<AppSettings>("app_settings_update", {
        input: { ...settingsInput(), verifactu_environment: environment, production_confirmed: environment === "production" },
      }),
    onSettingsSaved,
  );

  return {
    loading,
    loadError,
    demoSeedEnabled,
    company,
    customer,
    product,
    companyForm,
    customerForm,
    productForm,
    companies,
    customers,
    products,
    invoices,
    audit,
    fiscalRecords,
    progressRecords,
    fiscalChain,
    filters,
    pages,
    seriesConfigs,
    selectedSeries,
    seriesForm,
    invoiceLines,
    pricePending,
    notes,
    setNotes,
    dirty,
    detail,
    detailLoading,
    draft,
    issued,
    proposedNumber,
    activeSeries,
    fiscalYear,
    rectificationScenario,
    setRectificationScenario,
    rectificationReplacesFull,
    setRectificationReplacesFull,
    rectificationReason,
    setRectificationReason,
    rectificationMethod,
    setRectificationMethod,
    rectificationAdvice,
    appDefaults,
    appSettings,
    exportDir,
    defaultTerritoryFlags,
    endpointName,
    setEndpointName,
    passwordMode,
    setPasswordMode,
    aeatSendingEnabled,
    setAeatSendingEnabled,
    sendingEnvironment,
    sendingEnabled,
    sendingEndpoint: effectiveEndpoint(endpointName, sendingEnvironment),
    paths,
    canDraft,
    canIssue,
    onboardingReady,
    onboardingSteps,
    // acciones
    fillDemoData,
    saveSettings,
    setSendingEnvironment,
    pickExportDirectory,
    toggleTerritoryFlag,
    saveCompany,
    newCompanyForm,
    selectCompany,
    updateCompanyForm,
    saveCustomer,
    newCustomerForm,
    selectCustomer,
    updateCustomerForm,
    saveProduct,
    newProductForm,
    selectProduct,
    updateProductForm,
    productToFirstLine,
    configureSeries,
    updateSeriesForm,
    applySeriesPreset,
    selectInvoiceSeries,
    updateInvoiceLine,
    removeInvoiceLine,
    addInvoiceLine,
    newInvoice,
    loadDraft,
    loadDetail,
    saveDraft,
    pickLogo,
    clearLogo,
    issueInvoice,
    issueRectifyingInvoice,
    adviseRectification,
    setFilters,
    clearInvoiceFilters,
    searchInvoices,
    changePage,
    refreshData,
    verifyFiscalChain,
    pickSavePath,
    takePath,
    // Se aplanan en m: las pantallas y verify-ui-contract solo conocen los prefijos m/vf/docs/rec.
    ...exportsModel,
  };
}

/** Lo que reciben las pantallas. Tipado: un error en una pantalla rompe la compilación. */
export type Model = ReturnType<typeof useCumpleFactura>;
