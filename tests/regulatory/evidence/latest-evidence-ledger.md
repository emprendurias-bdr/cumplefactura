# CumpleFactura evidence ledger

- Generated: 2026-11-29T20:00:57.668Z
- Status: passed
- Matrix rows: 39
- Gate run id: 20261129-215854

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
| repo artifact matrix | `matrix` | 21203 | `a6dd7d8c0469e7a90e8ec61e04620edc57a58cfb1b787b25e36c7f7492c81a96` |
| repo artifact module_contract | `module_contract` | 24931 | `c9bf95677c6b85db86836d8be57abbdfa119d1b38a2af60e8484ded08a0a99d3` |
| repo artifact test_plan | `test_plan` | 7035 | `4be1e07310486f39bea5d7fae51d519261a2a33355e9dbdeba98e853dc8df5f7` |
| repo artifact package_scripts | `package_scripts` | 2144 | `0fc48b3dccf5f3cf308120b019fc1dc35bbbac9cc6806bc03253977d3d3b620a` |
| repo artifact regulatory_gate | `regulatory_gate` | 9204 | `1a7d8cba589099bb895556b44e7efc56a3f54f88444ef506c56de37caa6dc710` |
| repo artifact matrix_verifier | `matrix_verifier` | 2846 | `75e334f07bd26aaf425bac97414f8eb9cdec491f4592329d374bd9ea80a7e6d0` |
| repo artifact core_e2e_verifier | `core_e2e_verifier` | 1407 | `e28ef11c2ac06f1a423cb960e34f2ca4a18dd7780f5753fcced2024d4e1cf802` |
| repo artifact browser_smoke_verifier | `browser_smoke_verifier` | 19437 | `eaa5eb811e47e012dab6a45209a11c71fcb33c55d786504bb14eb024bf2e6b29` |
| repo artifact secret_scan_verifier | `secret_scan_verifier` | 3819 | `e5a4ebc7ecd40db1e0efe1144653e5d512b3526cb9334eda4393ed78642bb985` |
| repo artifact tauri_desktop_e2e_verifier | `tauri_desktop_e2e_verifier` | 12714 | `ffeb64663e6737e1095be10faaff4daf4b99e2bc43ab44e92bcb39fb2ac2e60e` |
| repo artifact ledger_verifier | `ledger_verifier` | 14804 | `f64d072e9201f161b9b1ff8ec156d80e022280004a97b3a9ff74a60fff7b3e85` |
| repo artifact sidecar_smoke_verifier | `sidecar_smoke_verifier` | 5876 | `dc85e78d56132516d4794f10ea9b0c56eb890bf2ac2e1ee3603f9f65fedfc005` |
| repo artifact sidecar_bundle_tool | `sidecar_bundle_tool` | 1530 | `16e01a433529b944c602d7a85f2664ff397868a6a0ae60fe89aa97be42e2d329` |
| repo artifact tools_lib | `tools_lib` | 4806 | `ebd78c9129373118b916f8d8fe3fe4c74c47c4606a3eb29887f06b8da84eaab4` |
| repo artifact fiscal_contract_lib | `fiscal_contract_lib` | 5893 | `d028c746e1b5cdad3894068e38bea21c09e18d6157cbdfcbd87a832e3aeabb6d` |
| repo artifact sidecar_architecture | `sidecar_architecture` | 20874 | `8b56849450eb459e787c148d75e58988e3b4eed456b4c615a6429a0828216c1b` |
| repo artifact external_acceptance_verifier | `external_acceptance_verifier` | 12335 | `e159fc2d4f2752043454b9cc20a5bb273fcbae15e4ec9c365441e9ae3b27ad48` |
| repo artifact external_readiness_verifier | `external_readiness_verifier` | 8735 | `a7e4544b63fae968a2f972846fe175b20117d624cf6b241e0edc765dda806e44` |
| repo artifact core_e2e_test | `core_e2e_test` | 11698 | `60ccdd89279cd7906235739259d518be7f9d1d73ac0297305eb64f3f102f9393` |
| repo artifact verifactu_fixture | `verifactu_fixture` | 2966 | `3b9fdb74e830c01159255dae9f045ebe29c62a22e932747e3ec4c9a2e9978ec0` |
| repo artifact external_acceptance_manifest_fixture | `external_acceptance_manifest_fixture` | 1401 | `4a4feca4f346ca96a0fe2f90799b6f675adad3784ebda3ac9a07165e09684104` |
| repo artifact next_mvp_plan | `next_mvp_plan` | 2842 | `efe443f6fa054642b0131826c5fbabe220e3871793183305e370c044c655f835` |
| evidence artifact latest_core_e2e_json | `latest_core_e2e_json` | 2141 | `abf10764b4c06019c3d5a57913fa9379a432b3bce2710cc4f98fdf625a1481ff` |
| evidence artifact latest_core_e2e_xml | `latest_core_e2e_xml` | 2923 | `7f83eac1aca7c14f2d58a902d77adf1fe23c41f7e5063b0801bc57493597dd1f` |
| evidence artifact latest_core_e2e_pdf | `latest_core_e2e_pdf` | 33662 | `6eac44c0feb31cd92162f4961822c5bf06b88a881f0ae113f797f04124c785a1` |
| evidence artifact latest_core_e2e_invoice_json | `latest_core_e2e_invoice_json` | 1675 | `8c9cd10f86485dd9728402bad295b3ea8b856df745f579faf943b0a2eba5061c` |
| evidence artifact latest_core_e2e_invoices_csv | `latest_core_e2e_invoices_csv` | 425 | `67107838d012945dce066cc83342d1a32c1b0e0f70d165e80aead07c699ce210` |
| evidence artifact latest_core_e2e_audit_json | `latest_core_e2e_audit_json` | 2840 | `f5b94c9a37c07ca42f82a8e1d9930fb29a542d076f56d2d089f199dbf102786e` |
| evidence artifact latest_browser_smoke_json | `latest_browser_smoke_json` | 1926 | `48b7f24d40e246bff59ab64e41e2c7f61399405ab51f6f652474a3739a86bb81` |
| evidence artifact latest_browser_smoke_png | `latest_browser_smoke_png` | 280135 | `4078fb15bb864bcb699deb97646e1be5aeef0434787969a127da01ed5f7dbb69` |
| evidence artifact latest_secret_scan_json | `latest_secret_scan_json` | 463 | `b11a738b0082f2a35decf6f5910eabc9706c597899a5bad72dfb38ab1a8082ce` |
| evidence artifact latest_secret_scan_md | `latest_secret_scan_md` | 421 | `a6360c4a49524f6d39c017ed886bd1303fe5933f841c7f072997fe97fbe85d6d` |
| evidence artifact latest_tauri_desktop_e2e_json | `latest_tauri_desktop_e2e_json` | 1763 | `5a566f4d537872701ab76a8428e3db73302733f9bdd6b97bb3e17fe80f9759fc` |
| evidence artifact latest_tauri_desktop_e2e_md | `latest_tauri_desktop_e2e_md` | 852 | `20d8c62debd86295ece6c9490b08628e0caa67a9cb264c09447a2033c7ddbb64` |
| evidence artifact latest_external_acceptance_json | `latest_external_acceptance_json` | 1011 | `f3f3f229c69142afea37fd6b480d8bbf38ab295dcff27a40dc8a0f7a1354c4bf` |
| evidence artifact latest_external_acceptance_md | `latest_external_acceptance_md` | 638 | `a26e3b2afee954951f5da7503fa5a7241cbb9d1dc4a7b44b1c20c64a98fca191` |
| evidence artifact latest_sidecar_smoke_json | `latest_sidecar_smoke_json` | 920 | `f7202367da3cd7b2730702eb24eebab2a4d4a753a230bbdb9bb7be4bb457277e` |
| evidence artifact latest_sidecar_smoke_md | `latest_sidecar_smoke_md` | 769 | `f5a7e00984349686114430b694697341f12a1234f6bc66b8c9918ab037a40a4a` |
| evidence artifact latest_external_readiness_json | `latest_external_readiness_json` | 7867 | `37b5be43ec8f6dc9b8f3e9c581c941e1f10ebe3c135e0a903381f3eaab0f48eb` |
| evidence artifact latest_external_readiness_md | `latest_external_readiness_md` | 1700 | `d0e4af44d0306430949d17c96a14975c27e2654662c44d3e6ec17ee4dcca3a31` |
| gate log 20261129-215854-browser_smoke.log | `20261129-215854-browser_smoke` | 708 | `104060b4a9a1377b905300bd36934ccd84bdad189976a53d71e409d0c5ebbdd6` |
| gate log 20261129-215854-cargo_test.log | `20261129-215854-cargo_test` | 45108 | `53ed4d8145a9b4dbfcfc408dda4fac217edb10544287f6a336138634fe3b9841` |
| gate log 20261129-215854-core_e2e.log | `20261129-215854-core_e2e` | 2640 | `4c8b438cd34d789910b00baccbfd593fcd2baa6579c6378f7135e95df85275d4` |
| gate log 20261129-215854-evidence_matrix.log | `20261129-215854-evidence_matrix` | 346 | `a1ebea688d927097c8e24fc0c475b06518b75cabde0bf6831b652e9b60e29ca6` |
| gate log 20261129-215854-external_acceptance.log | `20261129-215854-external_acceptance` | 878 | `336c8bd492e4b02d9827c47c46ad2c24bf6aa9b70e1d26a045489472083b8f4d` |
| gate log 20261129-215854-external_readiness.log | `20261129-215854-external_readiness` | 772 | `dc658a075162fa18eb784fb3fba335f00af1866c070c3cefceddf743e192e12c` |
| gate log 20261129-215854-npm_build.log | `20261129-215854-npm_build` | 1960 | `bbbe9014532ad3ea9812fc2c0eafa7e8a770e2958f3a7c916434f851217fd1de` |
| gate log 20261129-215854-secret_scan.log | `20261129-215854-secret_scan` | 642 | `fc13c3410cdaede26ba8ba14777710ed462f7edf5142aa4fca5fc2f0d4631de3` |
| gate log 20261129-215854-sidecar_build.log | `20261129-215854-sidecar_build` | 128 | `24a2fb9e220b881ed54fc68257264c500ab69cde39386992b1d1c4e52f8cb75f` |
| gate log 20261129-215854-sidecar_smoke.log | `20261129-215854-sidecar_smoke` | 662 | `9a5d5497b924832518e418d84e2cea5516caa142d70f04cf6ef0dfa9dee37e74` |
| gate log 20261129-215854-tauri_build.log | `20261129-215854-tauri_build` | 3126 | `9f3cc2f6ea5649c1ee52769dd1606ae68365599d09841b2c39abfb80d99b20f5` |
| gate log 20261129-215854-tauri_desktop_e2e.log | `20261129-215854-tauri_desktop_e2e` | 702 | `66ff17cbace6891ce1b1d6cac5f0bf0a34700ddc786243ae406df4dfbedec3f4` |
| gate log 20261129-215854-ui_contract.log | `20261129-215854-ui_contract` | 57422 | `2f55936761257a1e9ae57d97907d449ce24d8facd1be907cf0a736149617a874` |
| gate log 20261129-215854-verifactu_xsd_fixture.log | `20261129-215854-verifactu_xsd_fixture` | 706 | `e34097aa17fec64f47cd23c0605ae0dd3a03a13363920f03c6e23c8675c66b42` |
