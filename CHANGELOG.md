# Changelog

## 0.1.0 (2026-12-10)


### Features

* fetch prices from Nord Pool API with polling and harden MQTT ([d93f705](https://github.com/FruitieX/nordpool-mqtt/commit/d93f705fd849ea3eb19cf9bb4df77eccfee07462))
* influxdb2 support ([11112ba](https://github.com/FruitieX/nordpool-mqtt/commit/11112ba25806cb23fefc1c33daa43f0f6bee3bac))
* optional MQTT broker username and password ([f63225f](https://github.com/FruitieX/nordpool-mqtt/commit/f63225f55b10bc157423b59a3b330a7070528f67))
* write prices to several InfluxDB v2 targets ([7f979e7](https://github.com/FruitieX/nordpool-mqtt/commit/7f979e7427fc4456eef7ff9301099bae7d6801ba))


### Bug Fixes

* **deps:** drop unused rumqttc TLS stack and refresh lockfiles ([ddcc949](https://github.com/FruitieX/nordpool-mqtt/commit/ddcc9499f2a15cb9996b9a9caa8f799f749cfd05))
* **deps:** pin dependencies ([840c683](https://github.com/FruitieX/nordpool-mqtt/commit/840c683a753148a6cecfbad744ecadd8ab2886a1))
* **deps:** pin dependencies ([b171da2](https://github.com/FruitieX/nordpool-mqtt/commit/b171da26db6eef36f34f7e8473c5daaf19cf0a32))
* **deps:** update rust crate chrono to v0.4.40 ([#17](https://github.com/FruitieX/nordpool-mqtt/issues/17)) ([376e77e](https://github.com/FruitieX/nordpool-mqtt/commit/376e77ef77b95d15c4a4391ece6ccf8abd3ecc77))
* **deps:** update rust crate chrono to v0.4.41 ([#33](https://github.com/FruitieX/nordpool-mqtt/issues/33)) ([f0d1375](https://github.com/FruitieX/nordpool-mqtt/commit/f0d13759461f6ae01660cdeb66e589cfe1184ab1))
* **deps:** update rust crate chrono to v0.4.42 ([#80](https://github.com/FruitieX/nordpool-mqtt/issues/80)) ([df802a3](https://github.com/FruitieX/nordpool-mqtt/commit/df802a3e5b0661d34f66add75209304882fec971))
* **deps:** update rust crate chrono to v0.4.43 ([#134](https://github.com/FruitieX/nordpool-mqtt/issues/134)) ([b8be499](https://github.com/FruitieX/nordpool-mqtt/commit/b8be4990ec5f507aad4407914b2a1940e5ad5d0b))
* **deps:** update rust crate chrono to v0.4.44 ([#150](https://github.com/FruitieX/nordpool-mqtt/issues/150)) ([b7328f8](https://github.com/FruitieX/nordpool-mqtt/commit/b7328f83c1027cc8095e8d84b463457416d3ad0a))
* **deps:** update rust crate chrono to v0.4.45 ([#202](https://github.com/FruitieX/nordpool-mqtt/issues/202)) ([84673a0](https://github.com/FruitieX/nordpool-mqtt/commit/84673a082c1379dfffed57229fd91ec8c57da40e))
* **deps:** update rust crate color-eyre to v0.6.3 ([#18](https://github.com/FruitieX/nordpool-mqtt/issues/18)) ([de7e895](https://github.com/FruitieX/nordpool-mqtt/commit/de7e89574588cc6933258aaba4ea8b4b2d3f18aa))
* **deps:** update rust crate color-eyre to v0.6.5 ([#34](https://github.com/FruitieX/nordpool-mqtt/issues/34)) ([0890eee](https://github.com/FruitieX/nordpool-mqtt/commit/0890eee5869affb4d5ba0c365820ad5dbd7c214f))
* **deps:** update rust crate config to v0.15.11 ([#22](https://github.com/FruitieX/nordpool-mqtt/issues/22)) ([5909832](https://github.com/FruitieX/nordpool-mqtt/commit/5909832cd540dee951d58d2fd9c755dcc9f5be7b))
* **deps:** update rust crate config to v0.15.12 ([#55](https://github.com/FruitieX/nordpool-mqtt/issues/55)) ([2699440](https://github.com/FruitieX/nordpool-mqtt/commit/269944076aaffe87b4bf4806932b3555da644bb1))
* **deps:** update rust crate config to v0.15.13 ([#56](https://github.com/FruitieX/nordpool-mqtt/issues/56)) ([ac75265](https://github.com/FruitieX/nordpool-mqtt/commit/ac752658c85b8bd4c149c563eec106dbd8a1516a))
* **deps:** update rust crate config to v0.15.14 ([#72](https://github.com/FruitieX/nordpool-mqtt/issues/72)) ([ffd8a98](https://github.com/FruitieX/nordpool-mqtt/commit/ffd8a98e31f70e9d8dc5193d83d6070884b4a276))
* **deps:** update rust crate config to v0.15.15 ([#77](https://github.com/FruitieX/nordpool-mqtt/issues/77)) ([0b37b09](https://github.com/FruitieX/nordpool-mqtt/commit/0b37b09f159630fb416488f601b64cb0230de09a))
* **deps:** update rust crate config to v0.15.16 ([#88](https://github.com/FruitieX/nordpool-mqtt/issues/88)) ([1e24f56](https://github.com/FruitieX/nordpool-mqtt/commit/1e24f56d09a83c7c2155772a6c7cc494b01edecc))
* **deps:** update rust crate config to v0.15.17 ([#93](https://github.com/FruitieX/nordpool-mqtt/issues/93)) ([5a9924d](https://github.com/FruitieX/nordpool-mqtt/commit/5a9924db9abc046405ffdb095334510c75b42d1a))
* **deps:** update rust crate config to v0.15.18 ([#96](https://github.com/FruitieX/nordpool-mqtt/issues/96)) ([da2e94d](https://github.com/FruitieX/nordpool-mqtt/commit/da2e94d4f91ac7b3071a2f8386b18c740b0a6e7f))
* **deps:** update rust crate config to v0.15.19 ([#106](https://github.com/FruitieX/nordpool-mqtt/issues/106)) ([0b5d248](https://github.com/FruitieX/nordpool-mqtt/commit/0b5d2483f3ce1fc5aa8e559d9c504558a2bdca7c))
* **deps:** update rust crate config to v0.15.21 ([#162](https://github.com/FruitieX/nordpool-mqtt/issues/162)) ([01a3e6e](https://github.com/FruitieX/nordpool-mqtt/commit/01a3e6e56b92477d178871586424d4b78ca6312e))
* **deps:** update rust crate config to v0.15.22 ([#165](https://github.com/FruitieX/nordpool-mqtt/issues/165)) ([72ec46e](https://github.com/FruitieX/nordpool-mqtt/commit/72ec46ef8f593ae3224871441f92fece26fca5b8))
* **deps:** update rust crate config to v0.15.23 ([#187](https://github.com/FruitieX/nordpool-mqtt/issues/187)) ([ed433b7](https://github.com/FruitieX/nordpool-mqtt/commit/ed433b74019f287bbf4a89cbc549aa52de153936))
* **deps:** update rust crate config to v0.15.24 ([#205](https://github.com/FruitieX/nordpool-mqtt/issues/205)) ([b920b38](https://github.com/FruitieX/nordpool-mqtt/commit/b920b3819c3499782169c0e9bcb742065bde4f51))
* **deps:** update rust crate config to v0.15.25 ([#209](https://github.com/FruitieX/nordpool-mqtt/issues/209)) ([bc584b3](https://github.com/FruitieX/nordpool-mqtt/commit/bc584b3710173b62f37ee72d3b6979bcf6da6c0a))
* **deps:** update rust crate config to v0.15.26 ([#255](https://github.com/FruitieX/nordpool-mqtt/issues/255)) ([7de0bfc](https://github.com/FruitieX/nordpool-mqtt/commit/7de0bfc493ee601469f2b7d4d2892ecc5223c8b1))
* **deps:** update rust crate config to v0.15.27 ([#257](https://github.com/FruitieX/nordpool-mqtt/issues/257)) ([188f548](https://github.com/FruitieX/nordpool-mqtt/commit/188f548ed02f9232c9f41fc16d22912f03bf1c42))
* **deps:** update rust crate croner to v2.1.0 ([#23](https://github.com/FruitieX/nordpool-mqtt/issues/23)) ([4b2477d](https://github.com/FruitieX/nordpool-mqtt/commit/4b2477d1244ae772a1d74eca038ed96f1f6fb477))
* **deps:** update rust crate croner to v2.2.0 ([#46](https://github.com/FruitieX/nordpool-mqtt/issues/46)) ([030f9e2](https://github.com/FruitieX/nordpool-mqtt/commit/030f9e2ab4f6e18122ea1d9b701fc377cf64c8e5))
* **deps:** update rust crate eyre to v0.6.14 ([#237](https://github.com/FruitieX/nordpool-mqtt/issues/237)) ([fa495aa](https://github.com/FruitieX/nordpool-mqtt/commit/fa495aad213569812b6d7b7789c08ea8b0ac1f9a))
* **deps:** update rust crate futures to v0.3.32 ([#147](https://github.com/FruitieX/nordpool-mqtt/issues/147)) ([2354018](https://github.com/FruitieX/nordpool-mqtt/commit/235401853cc7316b7d223310d06dedcb11bfd3c2))
* **deps:** update rust crate futures to v0.3.33 ([#224](https://github.com/FruitieX/nordpool-mqtt/issues/224)) ([5101874](https://github.com/FruitieX/nordpool-mqtt/commit/51018745ef74604300c1f978d82e69cd9ec6a2a3))
* **deps:** update rust crate futures to v0.3.34 ([#238](https://github.com/FruitieX/nordpool-mqtt/issues/238)) ([8922f7f](https://github.com/FruitieX/nordpool-mqtt/commit/8922f7ff552243e269fd8bc96d6e43131960e9b8))
* **deps:** update rust crate log to v0.4.27 ([#19](https://github.com/FruitieX/nordpool-mqtt/issues/19)) ([708a650](https://github.com/FruitieX/nordpool-mqtt/commit/708a6506541f2792b311fbbcb08f71fdabb3adf6))
* **deps:** update rust crate log to v0.4.28 ([#78](https://github.com/FruitieX/nordpool-mqtt/issues/78)) ([d45885c](https://github.com/FruitieX/nordpool-mqtt/commit/d45885c16cbb5a3995a2e1e61d164c3256f263b7))
* **deps:** update rust crate log to v0.4.29 ([#116](https://github.com/FruitieX/nordpool-mqtt/issues/116)) ([830b09b](https://github.com/FruitieX/nordpool-mqtt/commit/830b09bd475e98c937ba0250f036b2b93456bc8a))
* **deps:** update rust crate log to v0.4.30 ([#196](https://github.com/FruitieX/nordpool-mqtt/issues/196)) ([8553c21](https://github.com/FruitieX/nordpool-mqtt/commit/8553c213f200b1cce2f4cc0ef77edfbb3ef72c4c))
* **deps:** update rust crate log to v0.4.31 ([#198](https://github.com/FruitieX/nordpool-mqtt/issues/198)) ([727a5b3](https://github.com/FruitieX/nordpool-mqtt/commit/727a5b3d27d04e90b469871257df21cfbfedcab8))
* **deps:** update rust crate log to v0.4.32 ([#201](https://github.com/FruitieX/nordpool-mqtt/issues/201)) ([b0d3050](https://github.com/FruitieX/nordpool-mqtt/commit/b0d30501439e65673c5375b3599cb6d6bc1998f6))
* **deps:** update rust crate log to v0.4.33 ([#207](https://github.com/FruitieX/nordpool-mqtt/issues/207)) ([6ce7ee7](https://github.com/FruitieX/nordpool-mqtt/commit/6ce7ee75eb4460509d36f85fbc6b94abbeacf625))
* **deps:** update rust crate log to v0.4.34 ([#243](https://github.com/FruitieX/nordpool-mqtt/issues/243)) ([942b5cb](https://github.com/FruitieX/nordpool-mqtt/commit/942b5cb8833f6822a643070835d8e5236db640bc))
* **deps:** update rust crate log to v0.4.35 ([#275](https://github.com/FruitieX/nordpool-mqtt/issues/275)) ([0fd72f7](https://github.com/FruitieX/nordpool-mqtt/commit/0fd72f75bbcfd349b493e4cb2f3913729d83cd5f))
* **deps:** update rust crate pretty_env_logger to v0.6.0 ([#285](https://github.com/FruitieX/nordpool-mqtt/issues/285)) ([959da4f](https://github.com/FruitieX/nordpool-mqtt/commit/959da4f9bc180ceb3dd139b7a888b968451aa878))
* **deps:** update rust crate rand to v0.10.4 ([#281](https://github.com/FruitieX/nordpool-mqtt/issues/281)) ([bf42df9](https://github.com/FruitieX/nordpool-mqtt/commit/bf42df966d68c9718518f797883c566b0bc1a125))
* **deps:** update rust crate rand to v0.10.5 ([#292](https://github.com/FruitieX/nordpool-mqtt/issues/292)) ([c79e1b6](https://github.com/FruitieX/nordpool-mqtt/commit/c79e1b64a0d945176187d998e1810870f1d1429f))
* **deps:** update rust crate rumqttc to v0.24.0 ([#26](https://github.com/FruitieX/nordpool-mqtt/issues/26)) ([95359a6](https://github.com/FruitieX/nordpool-mqtt/commit/95359a6c0af07b0a7006f01a7cc146118da68e43))
* **deps:** update rust crate rumqttc to v0.25.0 ([#82](https://github.com/FruitieX/nordpool-mqtt/issues/82)) ([1243274](https://github.com/FruitieX/nordpool-mqtt/commit/124327457c24b2e0c0a04725d76adac90fdd0037))
* **deps:** update rust crate rumqttc to v0.25.1 ([#110](https://github.com/FruitieX/nordpool-mqtt/issues/110)) ([903d3f4](https://github.com/FruitieX/nordpool-mqtt/commit/903d3f441c8ff4c4d6a3ddb98b4abec9450ae448))
* **deps:** update rust crate serde to v1.0.219 ([#20](https://github.com/FruitieX/nordpool-mqtt/issues/20)) ([72790a2](https://github.com/FruitieX/nordpool-mqtt/commit/72790a2a24ee7cbadb6916d587327dd74ef25d1d))
* **deps:** update rust crate serde to v1.0.221 ([#83](https://github.com/FruitieX/nordpool-mqtt/issues/83)) ([022ca0a](https://github.com/FruitieX/nordpool-mqtt/commit/022ca0a0991396fc91caaadee6ca7ab8eccff2ed))
* **deps:** update rust crate serde to v1.0.223 ([#86](https://github.com/FruitieX/nordpool-mqtt/issues/86)) ([ce0a95c](https://github.com/FruitieX/nordpool-mqtt/commit/ce0a95cb1d2c424ca913c04b7e85b9da4d73bcca))
* **deps:** update rust crate serde to v1.0.225 ([#89](https://github.com/FruitieX/nordpool-mqtt/issues/89)) ([3cf1640](https://github.com/FruitieX/nordpool-mqtt/commit/3cf1640aa8a597a0ef9836184e68f584cc1c74b4))
* **deps:** update rust crate serde to v1.0.226 ([#91](https://github.com/FruitieX/nordpool-mqtt/issues/91)) ([ff3035b](https://github.com/FruitieX/nordpool-mqtt/commit/ff3035bcd5c864f3d2ced25201f8d99248ab9bf7))
* **deps:** update rust crate serde to v1.0.228 ([#94](https://github.com/FruitieX/nordpool-mqtt/issues/94)) ([7123ddc](https://github.com/FruitieX/nordpool-mqtt/commit/7123ddc5d48e911d9bdac6604ecf7d20b5d29332))
* **deps:** update rust crate serde to v1.0.229 ([#225](https://github.com/FruitieX/nordpool-mqtt/issues/225)) ([4e4417c](https://github.com/FruitieX/nordpool-mqtt/commit/4e4417cb5575a72a44d449a9376e56b779336d02))
* **deps:** update rust crate serde to v1.0.230 ([#291](https://github.com/FruitieX/nordpool-mqtt/issues/291)) ([1087e6f](https://github.com/FruitieX/nordpool-mqtt/commit/1087e6f1cb084e089e38ae2d70de1b9cba16be86))
* **deps:** update rust crate serde_json to v1.0.140 ([#21](https://github.com/FruitieX/nordpool-mqtt/issues/21)) ([818e807](https://github.com/FruitieX/nordpool-mqtt/commit/818e807c94f7b90d99565492a0ee93d891bb250d))
* **deps:** update rust crate serde_json to v1.0.141 ([#59](https://github.com/FruitieX/nordpool-mqtt/issues/59)) ([1e9dbe9](https://github.com/FruitieX/nordpool-mqtt/commit/1e9dbe95ff5d32c9ca526c709d8f73f8060d4e0a))
* **deps:** update rust crate serde_json to v1.0.142 ([#63](https://github.com/FruitieX/nordpool-mqtt/issues/63)) ([a23ec75](https://github.com/FruitieX/nordpool-mqtt/commit/a23ec75f46aad2e18c23d77df9baf9b0b5e6d56c))
* **deps:** update rust crate serde_json to v1.0.143 ([#74](https://github.com/FruitieX/nordpool-mqtt/issues/74)) ([d51eb98](https://github.com/FruitieX/nordpool-mqtt/commit/d51eb988d8cd52b00fb2e9ca17e5a30800d91ffb))
* **deps:** update rust crate serde_json to v1.0.144 ([#84](https://github.com/FruitieX/nordpool-mqtt/issues/84)) ([779ed30](https://github.com/FruitieX/nordpool-mqtt/commit/779ed308bfed183f81fb253ae6a7500b059afb0d))
* **deps:** update rust crate serde_json to v1.0.145 ([#85](https://github.com/FruitieX/nordpool-mqtt/issues/85)) ([3f5f20b](https://github.com/FruitieX/nordpool-mqtt/commit/3f5f20bfaf0aca1b724ac60a3f0afdfc44c9ed71))
* **deps:** update rust crate serde_json to v1.0.146 ([#123](https://github.com/FruitieX/nordpool-mqtt/issues/123)) ([244c25f](https://github.com/FruitieX/nordpool-mqtt/commit/244c25fd9a8bfd42eb705f33b8b13c79f369f528))
* **deps:** update rust crate serde_json to v1.0.147 ([#124](https://github.com/FruitieX/nordpool-mqtt/issues/124)) ([54f55e2](https://github.com/FruitieX/nordpool-mqtt/commit/54f55e238d18ef564346fbee432a66a7f37e6253))
* **deps:** update rust crate serde_json to v1.0.148 ([#125](https://github.com/FruitieX/nordpool-mqtt/issues/125)) ([0163a3f](https://github.com/FruitieX/nordpool-mqtt/commit/0163a3f65edb4f720bde6dd543254c65e7a2c895))
* **deps:** update rust crate serde_json to v1.0.149 ([#129](https://github.com/FruitieX/nordpool-mqtt/issues/129)) ([8b5ca23](https://github.com/FruitieX/nordpool-mqtt/commit/8b5ca230cc7b9bf25308256f4af6b76d64c9f52a))
* **deps:** update rust crate serde_json to v1.0.150 ([#191](https://github.com/FruitieX/nordpool-mqtt/issues/191)) ([e32101d](https://github.com/FruitieX/nordpool-mqtt/commit/e32101d242db86fb78085bc45c6cacbc1f9e99e9))
* **deps:** update rust crate serde_json to v1.0.151 ([#227](https://github.com/FruitieX/nordpool-mqtt/issues/227)) ([dac98a6](https://github.com/FruitieX/nordpool-mqtt/commit/dac98a640c1aed4aee9becc6426c4f1cc873c578))
* **deps:** update rust crate serde_json to v1.0.152 ([#261](https://github.com/FruitieX/nordpool-mqtt/issues/261)) ([e1354d8](https://github.com/FruitieX/nordpool-mqtt/commit/e1354d83eb86adc4ff4d1571ed5a766b8764e9b7))
* **deps:** update rust crate serde_json to v1.0.154 ([#262](https://github.com/FruitieX/nordpool-mqtt/issues/262)) ([a39f930](https://github.com/FruitieX/nordpool-mqtt/commit/a39f930aa9cb0f23ead39a464bb09c026aebfcfe))
* **deps:** update rust crate serde_json to v1.0.157 ([#288](https://github.com/FruitieX/nordpool-mqtt/issues/288)) ([95c8635](https://github.com/FruitieX/nordpool-mqtt/commit/95c8635884b10bc2e67e951bb18b6e522990c675))
* **deps:** update rust crate tokio to v1.44.2 ([#27](https://github.com/FruitieX/nordpool-mqtt/issues/27)) ([32dbc56](https://github.com/FruitieX/nordpool-mqtt/commit/32dbc5607bb32e5cff5e9b490a70bd8300a65989))
* **deps:** update rust crate tokio to v1.45.0 ([#36](https://github.com/FruitieX/nordpool-mqtt/issues/36)) ([3237c9f](https://github.com/FruitieX/nordpool-mqtt/commit/3237c9f21e984e50ef3eca1611a8d919c4fbe6ae))
* **deps:** update rust crate tokio to v1.45.1 ([#40](https://github.com/FruitieX/nordpool-mqtt/issues/40)) ([46e404a](https://github.com/FruitieX/nordpool-mqtt/commit/46e404aa0a9245563c1eb54f4c5a8c573a3c3183))
* **deps:** update rust crate tokio to v1.46.0 ([#52](https://github.com/FruitieX/nordpool-mqtt/issues/52)) ([72ef270](https://github.com/FruitieX/nordpool-mqtt/commit/72ef27054aa1b923b788304440a5d8ffa5e3d01c))
* **deps:** update rust crate tokio to v1.46.1 ([#53](https://github.com/FruitieX/nordpool-mqtt/issues/53)) ([9921cf7](https://github.com/FruitieX/nordpool-mqtt/commit/9921cf758f3a96a7e5bd80b5cfa5b0d7b64fb443))
* **deps:** update rust crate tokio to v1.47.0 ([#61](https://github.com/FruitieX/nordpool-mqtt/issues/61)) ([3272333](https://github.com/FruitieX/nordpool-mqtt/commit/3272333cabf49cc5e92e3482e5f55033a13c0334))
* **deps:** update rust crate tokio to v1.47.1 ([#65](https://github.com/FruitieX/nordpool-mqtt/issues/65)) ([ffdcd74](https://github.com/FruitieX/nordpool-mqtt/commit/ffdcd7454be1eeddd36bcdfc8a69dff4a4d21dd3))
* **deps:** update rust crate tokio to v1.48.0 ([#98](https://github.com/FruitieX/nordpool-mqtt/issues/98)) ([ed6df63](https://github.com/FruitieX/nordpool-mqtt/commit/ed6df6334b9b0af219a86ab9f4cd94d489205276))
* **deps:** update rust crate tokio to v1.49.0 ([#127](https://github.com/FruitieX/nordpool-mqtt/issues/127)) ([f8eda02](https://github.com/FruitieX/nordpool-mqtt/commit/f8eda020e3cebeafaf130419e2183cffedb66bb2))
* **deps:** update rust crate tokio to v1.50.0 ([#154](https://github.com/FruitieX/nordpool-mqtt/issues/154)) ([18aaff9](https://github.com/FruitieX/nordpool-mqtt/commit/18aaff9d860973c20953f55f43b74432b975a8f2))
* **deps:** update rust crate tokio to v1.51.0 ([#170](https://github.com/FruitieX/nordpool-mqtt/issues/170)) ([a72f3fd](https://github.com/FruitieX/nordpool-mqtt/commit/a72f3fd05316b132ce32150606203e34c44ee46a))
* **deps:** update rust crate tokio to v1.51.1 ([#172](https://github.com/FruitieX/nordpool-mqtt/issues/172)) ([6cd8726](https://github.com/FruitieX/nordpool-mqtt/commit/6cd87263ad10585f122fc422ebb0b33e622f559f))
* **deps:** update rust crate tokio to v1.52.0 ([#176](https://github.com/FruitieX/nordpool-mqtt/issues/176)) ([55be06a](https://github.com/FruitieX/nordpool-mqtt/commit/55be06aed773ad9900738d848a070bd562caee7e))
* **deps:** update rust crate tokio to v1.52.1 ([#178](https://github.com/FruitieX/nordpool-mqtt/issues/178)) ([fdf3347](https://github.com/FruitieX/nordpool-mqtt/commit/fdf334717567c3cc010aa7a30b3c8270f650efc8))
* **deps:** update rust crate tokio to v1.52.2 ([#184](https://github.com/FruitieX/nordpool-mqtt/issues/184)) ([0d3cf14](https://github.com/FruitieX/nordpool-mqtt/commit/0d3cf14760ffde0a77012ecc9571880e535cff22))
* **deps:** update rust crate tokio to v1.52.3 ([#185](https://github.com/FruitieX/nordpool-mqtt/issues/185)) ([f9c9cd5](https://github.com/FruitieX/nordpool-mqtt/commit/f9c9cd5e2fa988294515d9e6bffd1df84065e570))
* **deps:** update rust crate tokio to v1.53.0 ([#223](https://github.com/FruitieX/nordpool-mqtt/issues/223)) ([ca7073e](https://github.com/FruitieX/nordpool-mqtt/commit/ca7073ed20c3fe9f115176ad0701144ccc8d8872))
* **deps:** update rust crate tokio to v1.53.1 ([#228](https://github.com/FruitieX/nordpool-mqtt/issues/228)) ([750dc43](https://github.com/FruitieX/nordpool-mqtt/commit/750dc43575ea79aa39f68cb0650e2dc65090f8da))
* **deps:** update rust crate tokio to v1.53.2 ([#259](https://github.com/FruitieX/nordpool-mqtt/issues/259)) ([89b3fe5](https://github.com/FruitieX/nordpool-mqtt/commit/89b3fe514a3cd2346eb8d4961bb8f1c17d9a81ae))
* **deps:** update rust crate tokio to v1.53.3 ([#264](https://github.com/FruitieX/nordpool-mqtt/issues/264)) ([bef00fe](https://github.com/FruitieX/nordpool-mqtt/commit/bef00fe2e65708173969cd60f2f320e2ce006600))
* **deps:** update rust crate tokio to v1.54.0 ([#268](https://github.com/FruitieX/nordpool-mqtt/issues/268)) ([ef4f81c](https://github.com/FruitieX/nordpool-mqtt/commit/ef4f81cd507ff04fd2654a478edc92168ad317c9))
* **deps:** update rust crate tokio to v1.54.1 ([#271](https://github.com/FruitieX/nordpool-mqtt/issues/271)) ([7bdbb16](https://github.com/FruitieX/nordpool-mqtt/commit/7bdbb163839df8074632d6a4e6d5cce984e6fed5))
* **deps:** update rust crates rand to v0.10.3 and reqwest to v0.13.5 ([cce9f71](https://github.com/FruitieX/nordpool-mqtt/commit/cce9f718ea84461a1c41f1eda99fda7ee92548ba))
* hardcode id and name fields ([2e83dd3](https://github.com/FruitieX/nordpool-mqtt/commit/2e83dd3acf895a1a78927c9c5cf33789b53f9d29))
* improve logic that waits for next hour ([b8166d8](https://github.com/FruitieX/nordpool-mqtt/commit/b8166d8976e3c3e88201efa5bf71bf4d039c2ccd))
* initial time was computed incorrectly ([cb600b9](https://github.com/FruitieX/nordpool-mqtt/commit/cb600b95a5b1a23254d7d09e49f2abf95a7a438e))


### Miscellaneous Chores

* release 0.1.0 ([1bce7bb](https://github.com/FruitieX/nordpool-mqtt/commit/1bce7bb7c9307dfbd7cb113d01323304d5289f8e))

## [0.1.3](https://github.com/FruitieX/nordpool-mqtt/compare/v0.1.2...v0.1.3) (2024-02-07)


### Bug Fixes

* hardcode id and name fields ([2e83dd3](https://github.com/FruitieX/nordpool-mqtt/commit/2e83dd3acf895a1a78927c9c5cf33789b53f9d29))

## [0.1.2](https://github.com/FruitieX/nordpool-mqtt/compare/v0.1.1...v0.1.2) (2024-02-07)


### Bug Fixes

* improve logic that waits for next hour ([b8166d8](https://github.com/FruitieX/nordpool-mqtt/commit/b8166d8976e3c3e88201efa5bf71bf4d039c2ccd))

## [0.1.1](https://github.com/FruitieX/nordpool-mqtt/compare/v0.1.0...v0.1.1) (2024-02-07)


### Bug Fixes

* initial time was computed incorrectly ([cb600b9](https://github.com/FruitieX/nordpool-mqtt/commit/cb600b95a5b1a23254d7d09e49f2abf95a7a438e))

## 0.1.0 (2024-02-07)


### Miscellaneous Chores

* release 0.1.0 ([1bce7bb](https://github.com/FruitieX/nordpool-mqtt/commit/1bce7bb7c9307dfbd7cb113d01323304d5289f8e))
