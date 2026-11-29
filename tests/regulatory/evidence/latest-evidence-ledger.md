# CumpleFactura evidence ledger

- Generated: 2026-11-29T16:34:53.578Z
- Status: passed
- Matrix rows: 36
- Gate run id: 20261129-183115

## Artifact Counts

- Normative sources: 6
- Repo artifacts: 22
- Evidence artifacts: 18
- Gate logs: 14

## Limits

- No artifact hash is a legal certification.
- No AEAT network transmission, CSV retrieval or external acceptance is performed by this ledger.
- External acceptance intake stores and hashes a redacted manifest only; without a supplied manifest it records not_provided.
- VERI*FACTU records are unsigned by design (RD 1007/2023 art. 16.3); real mTLS submission needs a certificate and CUMPLEFACTURA_SIDECAR_ALLOW_AEAT=1.
- Desktop Tauri standalone default is preflight; regulatory gate enables real WebDriver mode.

## SHA256

| Role | Id | Bytes | SHA256 |
|---|---|---:|---|
| normative source cumplefactura_technical_matrix | `cumplefactura_technical_matrix` | 5134 | `3df28ca08e5e677625256cf61a68a451d44b0bf9ca52b262acffe07e1a93f90a` |
| normative source verifactu_hash_detail_pdf | `verifactu_hash_detail_pdf` | 1174110 | `f4334c254bb875b417247b54315199f89d75a8c4814dfd1e86efec562653d7de` |
| normative source verifactu_signature_pdf | `verifactu_signature_pdf` | 1497921 | `60953acd5d437a745db9076377739d8ef3f05c31967c1424cd4f6a8ac04af481` |
| normative source verifactu_wsdl | `verifactu_wsdl` | 8780 | `05919120708ff7650612fa6683c9336eaf919335d9a4db10e86759190af48602` |
| normative source verifactu_suministro_lr_xsd | `verifactu_suministro_lr_xsd` | 1598 | `d85dfde01497c67e429145189e572c25ce338683f10935cf0d38018ff0eb970e` |
| normative source verifactu_suministro_informacion_xsd | `verifactu_suministro_informacion_xsd` | 50930 | `fb5a31c12a9ba30cdc2decd6dd4cd044b22ccda16cfe809619ae9f3acbc2151b` |
| repo artifact matrix | `matrix` | 17683 | `6b5c9a495db7f0cb82771722996be5ef681acdee8e4b192b0c8f2016c2918682` |
| repo artifact module_contract | `module_contract` | 24281 | `072f6d3ca6b30bbabd0c44c1784c953bb991a5c23fe3d8092f7cb117762c711b` |
| repo artifact test_plan | `test_plan` | 7035 | `4be1e07310486f39bea5d7fae51d519261a2a33355e9dbdeba98e853dc8df5f7` |
| repo artifact package_scripts | `package_scripts` | 2144 | `0fc48b3dccf5f3cf308120b019fc1dc35bbbac9cc6806bc03253977d3d3b620a` |
| repo artifact regulatory_gate | `regulatory_gate` | 9204 | `1a7d8cba589099bb895556b44e7efc56a3f54f88444ef506c56de37caa6dc710` |
| repo artifact matrix_verifier | `matrix_verifier` | 2846 | `75e334f07bd26aaf425bac97414f8eb9cdec491f4592329d374bd9ea80a7e6d0` |
| repo artifact core_e2e_verifier | `core_e2e_verifier` | 1407 | `e28ef11c2ac06f1a423cb960e34f2ca4a18dd7780f5753fcced2024d4e1cf802` |
| repo artifact browser_smoke_verifier | `browser_smoke_verifier` | 19227 | `70151f32cf4ced91edd15b61e5f393389f016fdf4cfb49bfb6ad8b95db523eae` |
| repo artifact secret_scan_verifier | `secret_scan_verifier` | 3819 | `e5a4ebc7ecd40db1e0efe1144653e5d512b3526cb9334eda4393ed78642bb985` |
| repo artifact tauri_desktop_e2e_verifier | `tauri_desktop_e2e_verifier` | 12714 | `a880be4d16c74b9b0e21462f48e7b928e506f52e4259650e085c2928cabddf36` |
| repo artifact ledger_verifier | `ledger_verifier` | 14804 | `f64d072e9201f161b9b1ff8ec156d80e022280004a97b3a9ff74a60fff7b3e85` |
| repo artifact sidecar_smoke_verifier | `sidecar_smoke_verifier` | 5876 | `dc85e78d56132516d4794f10ea9b0c56eb890bf2ac2e1ee3603f9f65fedfc005` |
| repo artifact sidecar_bundle_tool | `sidecar_bundle_tool` | 1530 | `16e01a433529b944c602d7a85f2664ff397868a6a0ae60fe89aa97be42e2d329` |
| repo artifact tools_lib | `tools_lib` | 4868 | `77e55313691f6c322074eb09f290fcda60c80f485e59e92cf5c3eeae7946a704` |
| repo artifact fiscal_contract_lib | `fiscal_contract_lib` | 5893 | `d028c746e1b5cdad3894068e38bea21c09e18d6157cbdfcbd87a832e3aeabb6d` |
| repo artifact sidecar_architecture | `sidecar_architecture` | 20415 | `a154dc454407f7f3fb58747997801ec28007b3afc745bd41b58fc0eb23d967a4` |
| repo artifact external_acceptance_verifier | `external_acceptance_verifier` | 12335 | `e159fc2d4f2752043454b9cc20a5bb273fcbae15e4ec9c365441e9ae3b27ad48` |
| repo artifact external_readiness_verifier | `external_readiness_verifier` | 8671 | `30b729012fe86a85192bc377cd461e381eef9bcf65f15feb707bd11fe943dcfc` |
| repo artifact core_e2e_test | `core_e2e_test` | 12459 | `19447478ff711ff779e5076f78eb06fd472f37a1326b855e8dea06944a39b2a5` |
| repo artifact verifactu_fixture | `verifactu_fixture` | 2966 | `3b9fdb74e830c01159255dae9f045ebe29c62a22e932747e3ec4c9a2e9978ec0` |
| repo artifact external_acceptance_manifest_fixture | `external_acceptance_manifest_fixture` | 1401 | `4a4feca4f346ca96a0fe2f90799b6f675adad3784ebda3ac9a07165e09684104` |
| repo artifact next_mvp_plan | `next_mvp_plan` | 2842 | `efe443f6fa054642b0131826c5fbabe220e3871793183305e370c044c655f835` |
| evidence artifact latest_core_e2e_json | `latest_core_e2e_json` | 2141 | `b0a4befa9ce674f635ca56b979e8d9fada83ce0abc075a8e7d88168629eb58c9` |
| evidence artifact latest_core_e2e_xml | `latest_core_e2e_xml` | 2921 | `c7c71f0279e83897af0ecc4e8ede84c84b9d692bbdfb2f865c1b0246328a99e9` |
| evidence artifact latest_core_e2e_pdf | `latest_core_e2e_pdf` | 34731 | `da1acbc58cc7ad8f750a4ad18a5a284dd513d0dc624a15dc09fdff5f2a3aec02` |
| evidence artifact latest_core_e2e_invoice_json | `latest_core_e2e_invoice_json` | 1409 | `194a652487bc6d292f8caaf9fe669ae0fb7420407465fb37a99f17c86530321f` |
| evidence artifact latest_core_e2e_invoices_csv | `latest_core_e2e_invoices_csv` | 608 | `fa983d1766b1f09924925de073455c4939955edbb4169d37f7b43ac0c8ac4329` |
| evidence artifact latest_core_e2e_audit_json | `latest_core_e2e_audit_json` | 2974 | `c96d8d2786a4fea082bde3a71b787b6df99b2017c5da68023939b7c3a00bd898` |
| evidence artifact latest_browser_smoke_json | `latest_browser_smoke_json` | 1926 | `fe396ff53a71c9ff87178dd8ff9f27de382c6220e1d54ff49cceddde9eb38437` |
| evidence artifact latest_browser_smoke_png | `latest_browser_smoke_png` | 237233 | `7f41bfca6871d3a1afa9220f48abd9d0b82859467d3a1fc2f470f045ffd766af` |
| evidence artifact latest_secret_scan_json | `latest_secret_scan_json` | 463 | `6f189945498168025e24c799855bfc86db9b9222d698a8e48ddc523e24a00457` |
| evidence artifact latest_secret_scan_md | `latest_secret_scan_md` | 421 | `c1a1c676c365a1c86255f186047b96a48f4ee3af468bc20c13f8b94b4f602831` |
| evidence artifact latest_tauri_desktop_e2e_json | `latest_tauri_desktop_e2e_json` | 1763 | `3d3136fddc87a9b00ebb77a9b137683c2dd3db8fa5bf9999a503f3acecb26ec0` |
| evidence artifact latest_tauri_desktop_e2e_md | `latest_tauri_desktop_e2e_md` | 852 | `acad801aac1ecb73085c3507962438fa0c42ebf9b3e6c5f13b2071bddd2051ff` |
| evidence artifact latest_external_acceptance_json | `latest_external_acceptance_json` | 1011 | `a9b760ae782c879c494c82df4e5f84fa2cf486ebaf88c28e4aed66470bf8a6dd` |
| evidence artifact latest_external_acceptance_md | `latest_external_acceptance_md` | 638 | `3cfdd6418f0c68ce433b1409b28a94f75291ebef4f7b2f039e76f54af9bcacf5` |
| evidence artifact latest_sidecar_smoke_json | `latest_sidecar_smoke_json` | 920 | `b2727c3642dca0df079f1f19f3bc1ba42fc8ef793ff0b1c896ec058a4d5c9f87` |
| evidence artifact latest_sidecar_smoke_md | `latest_sidecar_smoke_md` | 769 | `243ba51465fdb4281caf7d3c0c753579210750d2b010afc21dfacf12c4ce8b8a` |
| evidence artifact latest_external_readiness_json | `latest_external_readiness_json` | 7803 | `8259c746c42224e485b5b501d9a9c39e9f923d6fa9a6867c2930f1fd3f964d8a` |
| evidence artifact latest_external_readiness_md | `latest_external_readiness_md` | 1636 | `ea7ec1832bc07a6672c0ff0766c975854b75dec05ab25026aca186384169f24a` |
| gate log 20261129-183115-browser_smoke.log | `20261129-183115-browser_smoke` | 708 | `104060b4a9a1377b905300bd36934ccd84bdad189976a53d71e409d0c5ebbdd6` |
| gate log 20261129-183115-cargo_test.log | `20261129-183115-cargo_test` | 28434 | `38649a93656ca56a235af132504ba5a47da7a6d1efd0e4abc0f5564bd3451866` |
| gate log 20261129-183115-core_e2e.log | `20261129-183115-core_e2e` | 2640 | `966d08eb4baa0a6e12084025d30f3b57fde73076eb555cc35a503df3277301d2` |
| gate log 20261129-183115-evidence_matrix.log | `20261129-183115-evidence_matrix` | 346 | `2b445093a5a68587f74d32694bb09c0983df2689f246fce492f0d45c8d75bf98` |
| gate log 20261129-183115-external_acceptance.log | `20261129-183115-external_acceptance` | 878 | `336c8bd492e4b02d9827c47c46ad2c24bf6aa9b70e1d26a045489472083b8f4d` |
| gate log 20261129-183115-external_readiness.log | `20261129-183115-external_readiness` | 772 | `dc658a075162fa18eb784fb3fba335f00af1866c070c3cefceddf743e192e12c` |
| gate log 20261129-183115-npm_build.log | `20261129-183115-npm_build` | 1960 | `5ac3c4894c1879e3ae696bc72b23e40d30c4cec96f77c4c2dd88cb722e0a096c` |
| gate log 20261129-183115-secret_scan.log | `20261129-183115-secret_scan` | 642 | `fc13c3410cdaede26ba8ba14777710ed462f7edf5142aa4fca5fc2f0d4631de3` |
| gate log 20261129-183115-sidecar_build.log | `20261129-183115-sidecar_build` | 2394 | `4a5726b34235b75ae9ffe545accfe907f3f6c98af62412ac11c4d0b42410796f` |
| gate log 20261129-183115-sidecar_smoke.log | `20261129-183115-sidecar_smoke` | 662 | `9a5d5497b924832518e418d84e2cea5516caa142d70f04cf6ef0dfa9dee37e74` |
| gate log 20261129-183115-tauri_build.log | `20261129-183115-tauri_build` | 19910 | `8c0c0fb9f935cf34fb40df349f1b2883afff9363cffe44b3d480bb7ac3eee554` |
| gate log 20261129-183115-tauri_desktop_e2e.log | `20261129-183115-tauri_desktop_e2e` | 702 | `66ff17cbace6891ce1b1d6cac5f0bf0a34700ddc786243ae406df4dfbedec3f4` |
| gate log 20261129-183115-ui_contract.log | `20261129-183115-ui_contract` | 52418 | `d54e0372752da85c52b887943bda2b73435ec52d9ad595dedfcb739abc9fc458` |
| gate log 20261129-183115-verifactu_xsd_fixture.log | `20261129-183115-verifactu_xsd_fixture` | 706 | `e34097aa17fec64f47cd23c0605ae0dd3a03a13363920f03c6e23c8675c66b42` |
