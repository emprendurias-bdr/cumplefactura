# CumpleFactura evidence ledger

- Generated: 2026-11-30T17:26:16.722Z
- Status: passed
- Matrix rows: 39
- Gate run id: 20261130-192235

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
| repo artifact matrix | `matrix` | 21462 | `2108faa52657136f240f989dd4165d8d4f6c54b1d11a25e8e85897d24a008a9f` |
| repo artifact module_contract | `module_contract` | 26432 | `613573bbb612bd82432e9a8d598893b8944ec6cbfcf59b84d87f534ef72a083e` |
| repo artifact test_plan | `test_plan` | 7035 | `4be1e07310486f39bea5d7fae51d519261a2a33355e9dbdeba98e853dc8df5f7` |
| repo artifact package_scripts | `package_scripts` | 2083 | `6a759392e2de5f7a14e07d2347089eabc27a12929bcc8bc64d5b28f6e199704d` |
| repo artifact regulatory_gate | `regulatory_gate` | 10081 | `7d38a9bed28c98c6b32fe3397d9241411a8b3e28d7da1f63b8067ed6a9ea1466` |
| repo artifact matrix_verifier | `matrix_verifier` | 2498 | `1c6f90fb15ebf9a4e64cfc393837af7e1ce72af769c10be853f5e18256475bf9` |
| repo artifact core_e2e_verifier | `core_e2e_verifier` | 2249 | `aa3f8483fb6d09c79b297746d1a9c0e207869369d074a1afbf55cda0eeeeae65` |
| repo artifact browser_smoke_verifier | `browser_smoke_verifier` | 19818 | `12fb761ff29b24207d2a92419780f3166401d1cd84e0403974fc7274d60c2ccc` |
| repo artifact secret_scan_verifier | `secret_scan_verifier` | 4172 | `023409d246ab3dc847623c561aaf3904fc9779d327aae2d6b66620fa853010f1` |
| repo artifact tauri_desktop_e2e_verifier | `tauri_desktop_e2e_verifier` | 13537 | `301d076761cd642d287af20c113e42885bc5d309acfa92c4852e9c189f0285e4` |
| repo artifact ledger_verifier | `ledger_verifier` | 14902 | `53250898eee0dc0201fc4ffe406f49aeae81b2502170e02eb14654e8a404c042` |
| repo artifact sidecar_smoke_verifier | `sidecar_smoke_verifier` | 4710 | `608d26b696f474f7c76a9ff774415957718433075d75cefed907381d14dd483b` |
| repo artifact sidecar_bundle_tool | `sidecar_bundle_tool` | 1530 | `16e01a433529b944c602d7a85f2664ff397868a6a0ae60fe89aa97be42e2d329` |
| repo artifact tools_lib | `tools_lib` | 9404 | `a18f8e74474251ba8523bddb5e2a8a4878402fb30eb39a739b2cef804ce8f17b` |
| repo artifact fiscal_contract_lib | `fiscal_contract_lib` | 6045 | `496befde1be90e9f945b31bc2a79b756a2889636f6eeebecd68a7aad69abdab6` |
| repo artifact sidecar_architecture | `sidecar_architecture` | 21680 | `5f79477bfe4bace4fc23e1034b953b8aaf126736864f74cfb0ac843faf55804c` |
| repo artifact external_acceptance_verifier | `external_acceptance_verifier` | 12951 | `0990559e5eee13cf9f3d07a926da912d34ba99a8d5489b43b5b9e5a8be90c041` |
| repo artifact external_readiness_verifier | `external_readiness_verifier` | 7901 | `4c0788b457a619f08e8e368b1aefd9fb2b10e29a9f71b06e54d0387700ae5210` |
| repo artifact core_e2e_test | `core_e2e_test` | 11838 | `883daefa4107075b74e1e76286a42828bdb64f6ce9e58804cea5df5ecdd3d7ef` |
| repo artifact verifactu_fixture | `verifactu_fixture` | 2966 | `3b9fdb74e830c01159255dae9f045ebe29c62a22e932747e3ec4c9a2e9978ec0` |
| repo artifact external_acceptance_manifest_fixture | `external_acceptance_manifest_fixture` | 1401 | `4a4feca4f346ca96a0fe2f90799b6f675adad3784ebda3ac9a07165e09684104` |
| repo artifact next_mvp_plan | `next_mvp_plan` | 2842 | `efe443f6fa054642b0131826c5fbabe220e3871793183305e370c044c655f835` |
| evidence artifact latest_core_e2e_json | `latest_core_e2e_json` | 2146 | `b1655e696182dbf11a38e37bc62918882fa1d0b2184c37d380a5eff0c28b320c` |
| evidence artifact latest_core_e2e_xml | `latest_core_e2e_xml` | 2923 | `190ef5ad184bb28321731288f6ea170e0addd9df7fa162fc8b50cfd447070b6d` |
| evidence artifact latest_core_e2e_pdf | `latest_core_e2e_pdf` | 33662 | `7344b3bbdd1b8a10f03addc67351278e3fd261bdd51116dbe2d796308467f38a` |
| evidence artifact latest_core_e2e_invoice_json | `latest_core_e2e_invoice_json` | 1675 | `ddcfa41950138071ad627da81964d0ee113f367c060043f8fed503441f4c10f5` |
| evidence artifact latest_core_e2e_invoices_csv | `latest_core_e2e_invoices_csv` | 428 | `81474958e2c6713e5ed7fb75d4d3cefc9c5645a05bf8df8ea8622eec408e208e` |
| evidence artifact latest_core_e2e_audit_json | `latest_core_e2e_audit_json` | 2840 | `69d2952c8fada1a3af324c854b30650654ed991b7ca94fa2d028632fe143eb23` |
| evidence artifact latest_browser_smoke_json | `latest_browser_smoke_json` | 1929 | `f99da5f4b28c413d9c6f851b062f06bdf607702dde40a61131515ffc417f5cb8` |
| evidence artifact latest_browser_smoke_png | `latest_browser_smoke_png` | 279958 | `e71e22d16268b5dc21d1b88bd362b0ed6b6a449ec001dad49c6b5a6f59eb0e4d` |
| evidence artifact latest_secret_scan_json | `latest_secret_scan_json` | 463 | `3ec96257fca8796934e74cc239157bf0f9ae396b04eda52c1050bf07d92e58c6` |
| evidence artifact latest_secret_scan_md | `latest_secret_scan_md` | 421 | `e6c83f81bc02ee42c39bb276ea338e899d13e6e9de3fae0a91fbfc3120113508` |
| evidence artifact latest_tauri_desktop_e2e_json | `latest_tauri_desktop_e2e_json` | 1765 | `a229ec29c2c79dfe3aa19a8c08485e8c100d030bf15ea99548114632b43acc15` |
| evidence artifact latest_tauri_desktop_e2e_md | `latest_tauri_desktop_e2e_md` | 853 | `983a22ab68c33e6d3527791a8f65accbfcfe37210cfadf7842805bbfcca42eac` |
| evidence artifact latest_external_acceptance_json | `latest_external_acceptance_json` | 1012 | `f51cc7518501d50b34126c843926452d1f1fce82dcb856bf57bc9f63607b7e8d` |
| evidence artifact latest_external_acceptance_md | `latest_external_acceptance_md` | 638 | `25516f24545637709409bd92043db08132857df69fd811aca0c6246f0d2b190b` |
| evidence artifact latest_sidecar_smoke_json | `latest_sidecar_smoke_json` | 921 | `f0098e61da1b5d2aaea4b0702ad895a284b7036541efdb5b441f21370a53b3f7` |
| evidence artifact latest_sidecar_smoke_md | `latest_sidecar_smoke_md` | 770 | `f2e0b664501f8c8be4710b693382620ab5e4eb9b38c700e7ccab43d39e15f99e` |
| evidence artifact latest_external_readiness_json | `latest_external_readiness_json` | 6943 | `789fe215990ff9367e7a2a6bc6dd6993d796f0e52ddd928c3837323ab42a5570` |
| evidence artifact latest_external_readiness_md | `latest_external_readiness_md` | 1700 | `26f1ef7d54197457dcc6c4a935af080edb7dded428f3006e64fc18e56a2287d2` |
| gate log 20261130-192235-browser_smoke.log | `20261130-192235-browser_smoke` | 712 | `8a71d29d5a7f1d6d35f51e1eece4ce95cd43951fb4edc774ce899446944046ae` |
| gate log 20261130-192235-cargo_test.log | `20261130-192235-cargo_test` | 47228 | `ed3fb38323be0544562e41af4f1edd4f1815a2873ca1fa3744abdd2f146ef587` |
| gate log 20261130-192235-core_e2e.log | `20261130-192235-core_e2e` | 2652 | `29f210df75d9cad7a590e923f781eb28843f666615c4259cc05e0c731064bc26` |
| gate log 20261130-192235-evidence_matrix.log | `20261130-192235-evidence_matrix` | 346 | `a1ebea688d927097c8e24fc0c475b06518b75cabde0bf6831b652e9b60e29ca6` |
| gate log 20261130-192235-external_acceptance.log | `20261130-192235-external_acceptance` | 882 | `639c9840bc5b2bace16873e0173aed6c205f7c4e2012b83feb7ad9eebc00174b` |
| gate log 20261130-192235-external_readiness.log | `20261130-192235-external_readiness` | 776 | `cad685e07d03442cc9ddeec4ca679c349fe4bad070d6897cb3346914262e74e3` |
| gate log 20261130-192235-npm_build.log | `20261130-192235-npm_build` | 1960 | `ced215a76b66540b779660606e1035f213437ce7cf5680b1f842d7eb52e0e50c` |
| gate log 20261130-192235-secret_scan.log | `20261130-192235-secret_scan` | 646 | `dafc210c91dc95e2ab979e51d05cc202a749b221acad019721de96ef8185928a` |
| gate log 20261130-192235-sidecar_build.log | `20261130-192235-sidecar_build` | 2396 | `3f19cac30c2dd376de94a15daad63300127282a1e4ddf5b3052e7d61ac4730d0` |
| gate log 20261130-192235-sidecar_smoke.log | `20261130-192235-sidecar_smoke` | 666 | `2e8c423ff43c325a64d8fe3ce82dd614b4ffc3b76e7ab246744472005560c6d8` |
| gate log 20261130-192235-tauri_build.log | `20261130-192235-tauri_build` | 19916 | `3cda49135b046dc161ed008f86fb9f3874a2a1f063f65fe99df9a66d85f01136` |
| gate log 20261130-192235-tauri_desktop_e2e.log | `20261130-192235-tauri_desktop_e2e` | 706 | `539cbb98b1f8398cb2a42a74cea1da1ded8067d8c5cb267794a0cb9989cbd5d4` |
| gate log 20261130-192235-ui_contract.log | `20261130-192235-ui_contract` | 58118 | `35645fc8900903812eb5c1ba8592d7051063c1de2a16925c57b13b1117db524f` |
| gate log 20261130-192235-verifactu_xsd_fixture.log | `20261130-192235-verifactu_xsd_fixture` | 708 | `41e863c915b495e5151a0147656e18c8267f67c9e2d13d0d6347d8825494267a` |
