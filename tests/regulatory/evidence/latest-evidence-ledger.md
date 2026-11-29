# CumpleFactura evidence ledger

- Generated: 2026-11-29T17:14:49.928Z
- Status: passed
- Matrix rows: 39
- Gate run id: 20261129-191259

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
| repo artifact matrix | `matrix` | 20670 | `f9943ea102c010d33a197f9a252292d7a812853b1d2d4ccee314fdc3a3c1a917` |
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
| repo artifact tools_lib | `tools_lib` | 4868 | `77e55313691f6c322074eb09f290fcda60c80f485e59e92cf5c3eeae7946a704` |
| repo artifact fiscal_contract_lib | `fiscal_contract_lib` | 5893 | `d028c746e1b5cdad3894068e38bea21c09e18d6157cbdfcbd87a832e3aeabb6d` |
| repo artifact sidecar_architecture | `sidecar_architecture` | 20874 | `8b56849450eb459e787c148d75e58988e3b4eed456b4c615a6429a0828216c1b` |
| repo artifact external_acceptance_verifier | `external_acceptance_verifier` | 12335 | `e159fc2d4f2752043454b9cc20a5bb273fcbae15e4ec9c365441e9ae3b27ad48` |
| repo artifact external_readiness_verifier | `external_readiness_verifier` | 8735 | `a7e4544b63fae968a2f972846fe175b20117d624cf6b241e0edc765dda806e44` |
| repo artifact core_e2e_test | `core_e2e_test` | 11698 | `60ccdd89279cd7906235739259d518be7f9d1d73ac0297305eb64f3f102f9393` |
| repo artifact verifactu_fixture | `verifactu_fixture` | 2966 | `3b9fdb74e830c01159255dae9f045ebe29c62a22e932747e3ec4c9a2e9978ec0` |
| repo artifact external_acceptance_manifest_fixture | `external_acceptance_manifest_fixture` | 1401 | `4a4feca4f346ca96a0fe2f90799b6f675adad3784ebda3ac9a07165e09684104` |
| repo artifact next_mvp_plan | `next_mvp_plan` | 2842 | `efe443f6fa054642b0131826c5fbabe220e3871793183305e370c044c655f835` |
| evidence artifact latest_core_e2e_json | `latest_core_e2e_json` | 2141 | `0b0304e9fe40cc2b3935a5d63257a2b62af2c61a1d1d5657d8057efef44d8f52` |
| evidence artifact latest_core_e2e_xml | `latest_core_e2e_xml` | 2923 | `8a7bc571b3884d055a1ea70913a564f6cf5fbec874a4587121b05b74f505ff08` |
| evidence artifact latest_core_e2e_pdf | `latest_core_e2e_pdf` | 33662 | `7771505d5d47c298f2ca3cd2f3ae57243841dec1da6d2f1b3b3baffea714d22e` |
| evidence artifact latest_core_e2e_invoice_json | `latest_core_e2e_invoice_json` | 1675 | `01526cba0746a46d35aab8b6e63587c5f038fb0484e2c6cd0c25e962d3de4162` |
| evidence artifact latest_core_e2e_invoices_csv | `latest_core_e2e_invoices_csv` | 428 | `058989d0aa91fae9ee4f7ca7f92d2c1d071be339a038ed8282c0b6bb36f6ed8e` |
| evidence artifact latest_core_e2e_audit_json | `latest_core_e2e_audit_json` | 2840 | `aaf3d5bf2a526a8e26bdfd4aae216e605f5586947a8f238f4000fd799e5c865b` |
| evidence artifact latest_browser_smoke_json | `latest_browser_smoke_json` | 1926 | `7940f62ebe5ffd70047a78826027719eb09d45bb5b99e922c14d3a04462d0289` |
| evidence artifact latest_browser_smoke_png | `latest_browser_smoke_png` | 279143 | `d8cf1f64aa7149e77f62250c3aa4d79e33cfeebd0badc8cb8b41ff466b9e3cdc` |
| evidence artifact latest_secret_scan_json | `latest_secret_scan_json` | 463 | `9bcb06816bd0a1faf9f534d59c976868d346db02dda805bd14111f860191c898` |
| evidence artifact latest_secret_scan_md | `latest_secret_scan_md` | 421 | `fca7dce305a1ef7b4043d744cc2f924fa6b6d308fe23d314b71f33246466caaf` |
| evidence artifact latest_tauri_desktop_e2e_json | `latest_tauri_desktop_e2e_json` | 1763 | `fde697b6df80f01b4d001617ce65b44a36138f04ad28009b6238ac51ca9b58bd` |
| evidence artifact latest_tauri_desktop_e2e_md | `latest_tauri_desktop_e2e_md` | 852 | `d9ae82059e2da35d49a0212191d6b0a3542a42f2a3a1351b249f207b18b3f230` |
| evidence artifact latest_external_acceptance_json | `latest_external_acceptance_json` | 1011 | `f88474c793d64f4811777b3354d947776e093327921c88fd0b51a77f254cb2da` |
| evidence artifact latest_external_acceptance_md | `latest_external_acceptance_md` | 638 | `9ee8ec434fec065ba6fa549689b2f480ffce151f41469bbe5a26ee847d230f91` |
| evidence artifact latest_sidecar_smoke_json | `latest_sidecar_smoke_json` | 920 | `8e0f8a357f0a761e59fe600ea744cc8374e46f97ac3a975726127ad6c866b46a` |
| evidence artifact latest_sidecar_smoke_md | `latest_sidecar_smoke_md` | 769 | `0950a4a964fc42285092d4688fc5eb3027a1a839c152c59f15527d180f988c81` |
| evidence artifact latest_external_readiness_json | `latest_external_readiness_json` | 7867 | `04192d57c7e21280d0e68d53451da3a8f1bd566ecd3c8f97ebee79fbda9a0f82` |
| evidence artifact latest_external_readiness_md | `latest_external_readiness_md` | 1700 | `ebaa6b46b755bb2f627419f7a2c53aaec15cc3c316c99ff155be865b4ffbbb96` |
| gate log 20261129-191259-browser_smoke.log | `20261129-191259-browser_smoke` | 708 | `104060b4a9a1377b905300bd36934ccd84bdad189976a53d71e409d0c5ebbdd6` |
| gate log 20261129-191259-cargo_test.log | `20261129-191259-cargo_test` | 43310 | `fdd12d377f30f228d568d84185d076c337c97876808d7f2f885a54e5b6699e2c` |
| gate log 20261129-191259-core_e2e.log | `20261129-191259-core_e2e` | 2640 | `051a40b425392b15d22317d7256cdb199e07ef1f03e15ba461c28496ca20004a` |
| gate log 20261129-191259-evidence_matrix.log | `20261129-191259-evidence_matrix` | 346 | `a1ebea688d927097c8e24fc0c475b06518b75cabde0bf6831b652e9b60e29ca6` |
| gate log 20261129-191259-external_acceptance.log | `20261129-191259-external_acceptance` | 878 | `336c8bd492e4b02d9827c47c46ad2c24bf6aa9b70e1d26a045489472083b8f4d` |
| gate log 20261129-191259-external_readiness.log | `20261129-191259-external_readiness` | 772 | `dc658a075162fa18eb784fb3fba335f00af1866c070c3cefceddf743e192e12c` |
| gate log 20261129-191259-npm_build.log | `20261129-191259-npm_build` | 1960 | `4b7642a6e4b929b3557dc347f19a0a927aef8c48ca4d3055f6f0c104534407bc` |
| gate log 20261129-191259-secret_scan.log | `20261129-191259-secret_scan` | 642 | `fc13c3410cdaede26ba8ba14777710ed462f7edf5142aa4fca5fc2f0d4631de3` |
| gate log 20261129-191259-sidecar_build.log | `20261129-191259-sidecar_build` | 578 | `4d31d43ac02e369fb1a8629ddfc090811bff33fd32b66c5ce6b7a8ca363abd6b` |
| gate log 20261129-191259-sidecar_smoke.log | `20261129-191259-sidecar_smoke` | 662 | `9a5d5497b924832518e418d84e2cea5516caa142d70f04cf6ef0dfa9dee37e74` |
| gate log 20261129-191259-tauri_build.log | `20261129-191259-tauri_build` | 3360 | `faa6fcc8b1963009d562f400d4364d7cf5c24414b2085202c3254f6151df1a88` |
| gate log 20261129-191259-tauri_desktop_e2e.log | `20261129-191259-tauri_desktop_e2e` | 702 | `66ff17cbace6891ce1b1d6cac5f0bf0a34700ddc786243ae406df4dfbedec3f4` |
| gate log 20261129-191259-ui_contract.log | `20261129-191259-ui_contract` | 57422 | `2f55936761257a1e9ae57d97907d449ce24d8facd1be907cf0a736149617a874` |
| gate log 20261129-191259-verifactu_xsd_fixture.log | `20261129-191259-verifactu_xsd_fixture` | 706 | `e34097aa17fec64f47cd23c0605ae0dd3a03a13363920f03c6e23c8675c66b42` |
