# Changelog

## [0.16.3](https://github.com/vnghia/nghe/compare/v0.16.2...v0.16.3) (2026-12-31)


### Bug Fixes

* **backend/filesystem:** use stream for scan directory ([#1215](https://github.com/vnghia/nghe/issues/1215)) ([5560372](https://github.com/vnghia/nghe/commit/556037219dcfef5d89587d193db9e3603c8d666a))
* **ci:** disable freebsd build ([#1280](https://github.com/vnghia/nghe/issues/1280)) ([a8d197c](https://github.com/vnghia/nghe/commit/a8d197c634a9c145357cf8746e3305ad33e73bea))
* **deps:** update rust crate aws-smithy-types-convert to 0.62.0 ([#1241](https://github.com/vnghia/nghe/issues/1241)) ([7a9d55e](https://github.com/vnghia/nghe/commit/7a9d55ed17b33d2a146a12f3afd77f959c84d869))
* **deps:** update rust crate diesel to 2.4.0 ([#1284](https://github.com/vnghia/nghe/issues/1284)) ([3c4d552](https://github.com/vnghia/nghe/commit/3c4d552519d90ee8eea9dbf0537551f37b4634c2))
* **deps:** update rust crate figment to 0.11.0 ([#1276](https://github.com/vnghia/nghe/issues/1276)) ([9e076dc](https://github.com/vnghia/nghe/commit/9e076dceadc8c2865b163107f56e3a485e5fb5cd))
* **deps:** update rust crate itertools to 0.16.0 ([#1261](https://github.com/vnghia/nghe/issues/1261)) ([fb9159a](https://github.com/vnghia/nghe/commit/fb9159a999feba5b95d152c4ff5b4f845dfe4973))
* **deps:** update rust crate lofty to 0.26.0 ([#1251](https://github.com/vnghia/nghe/issues/1251)) ([926a9b8](https://github.com/vnghia/nghe/commit/926a9b839a8407f51128aa8c481d7e66c95c1e91))
* **deps:** update rust crate rustfs-mimalloc to 0.8.0 ([#1252](https://github.com/vnghia/nghe/issues/1252)) ([9d8f5f6](https://github.com/vnghia/nghe/commit/9d8f5f6a275533965080c5c5aebf8bb96b33d3e4))

## [0.16.2](https://github.com/vnghia/nghe/compare/v0.16.1...v0.16.2) (2026-10-30)


### Bug Fixes

* **backend/informant:** enable lastfm and spotify test independently ([#1212](https://github.com/vnghia/nghe/issues/1212)) ([f8352f8](https://github.com/vnghia/nghe/commit/f8352f89244152d321b55cff8e46fe6607c02fec))
* **deps:** use system aws-lc instead of rebuilding ([#1211](https://github.com/vnghia/nghe/issues/1211)) ([8a83926](https://github.com/vnghia/nghe/commit/8a8392633ad4bd7016b71162d0402b696ae31916))

## [0.16.1](https://github.com/vnghia/nghe/compare/v0.16.0...v0.16.1) (2026-10-26)


### Bug Fixes

* **backend:** avoid unnecessary transcoding ([#1208](https://github.com/vnghia/nghe/issues/1208)) ([480dffa](https://github.com/vnghia/nghe/commit/480dffa98c548995e88529ed33b79e5936256fce))

## [0.16.0](https://github.com/vnghia/nghe/compare/v0.15.1...v0.16.0) (2026-10-25)


### Features

* **ffmpeg:** use rust for reading transcoding input ([#1200](https://github.com/vnghia/nghe/issues/1200)) ([b3f2bc3](https://github.com/vnghia/nghe/commit/b3f2bc34a952bdd15cf0eab0c9004babf210025e))


### Bug Fixes

* **ci:** add cacert for rustls ([#1204](https://github.com/vnghia/nghe/issues/1204)) ([3b8e6d4](https://github.com/vnghia/nghe/commit/3b8e6d45f172bd5cc87beeb30566b59b35d3e749))
* cleanup unused frontend crate ([#1201](https://github.com/vnghia/nghe/issues/1201)) ([83f26d9](https://github.com/vnghia/nghe/commit/83f26d9f594fd35ea179e894ddf44ec7517db7d4))
* **deps:** replace s3 with official aws-sdk-s3 ([#1199](https://github.com/vnghia/nghe/issues/1199)) ([2cd828a](https://github.com/vnghia/nghe/commit/2cd828adec168c66d6ad786ed21f0532473e8d2a))

## [0.15.1](https://github.com/vnghia/nghe/compare/v0.15.0...v0.15.1) (2026-10-23)


### Bug Fixes

* use list-form for docker healthcheck ([#1196](https://github.com/vnghia/nghe/issues/1196)) ([afa5ac1](https://github.com/vnghia/nghe/commit/afa5ac16ae93eb0fd82b1d0f65ec1bad90b6211b))

## [0.15.0](https://github.com/vnghia/nghe/compare/v0.14.3...v0.15.0) (2026-10-23)


### ⚠ BREAKING CHANGES

* fix inconsistency in parsing env and add parsing env for cli ([#1194](https://github.com/vnghia/nghe/issues/1194))

### Features

* add command line ([#1172](https://github.com/vnghia/nghe/issues/1172)) ([23b31eb](https://github.com/vnghia/nghe/commit/23b31eb736d39b4c6ce77a4a7134e3e2e0984969))
* add more routes to command line ([#1174](https://github.com/vnghia/nghe/issues/1174)) ([af99979](https://github.com/vnghia/nghe/commit/af999799d4cf0133bb09724822ad8351347fd970))
* fix inconsistency in parsing env and add parsing env for cli ([#1194](https://github.com/vnghia/nghe/issues/1194)) ([189e5f3](https://github.com/vnghia/nghe/commit/189e5f30a4d280044d7f4b94c3afa68f751b583f))
* prepare for command line interface ([#1165](https://github.com/vnghia/nghe/issues/1165)) ([5e97c28](https://github.com/vnghia/nghe/commit/5e97c28a475f7e0f50b5ca8595ffb0107d426e2b))
* prepare for command line interface ([#1166](https://github.com/vnghia/nghe/issues/1166)) ([01d2af4](https://github.com/vnghia/nghe/commit/01d2af41c49147e281d9ea9e022c8e66082b95d9))


### Bug Fixes

* **api:** return error as json with code and message ([#1167](https://github.com/vnghia/nghe/issues/1167)) ([f29f884](https://github.com/vnghia/nghe/commit/f29f884d54cec501330e4483b92c1c04789f0c0f))
* **api:** unify api cargo features ([#1185](https://github.com/vnghia/nghe/issues/1185)) ([8af19a5](https://github.com/vnghia/nghe/commit/8af19a518eb3e1cc5d60f9c38970a66a58946137))
* **deps:** update rust crate loole to 0.6.0 ([#1168](https://github.com/vnghia/nghe/issues/1168)) ([4ab45ed](https://github.com/vnghia/nghe/commit/4ab45edc4e87e8c5a2e363a3266aa0aa7ad8bbad))
* **deps:** update rust crate rustfs-mimalloc to 0.6.0 ([#1179](https://github.com/vnghia/nghe/issues/1179)) ([5087e1d](https://github.com/vnghia/nghe/commit/5087e1dbe189f3ed1c2982261e848f8c4c3f373b))
* **deps:** update rust crate rustfs-mimalloc to 0.7.0 ([#1181](https://github.com/vnghia/nghe/issues/1181)) ([9ac53e7](https://github.com/vnghia/nghe/commit/9ac53e7f0f75c54ff790752cea9b8940e311f890))
* **deps:** update rust crate typed-path to 0.13.0 ([#1188](https://github.com/vnghia/nghe/issues/1188)) ([2f3c75c](https://github.com/vnghia/nghe/commit/2f3c75cb94c196cdbc8dcf1487b46a7a241c6eed))

## [0.14.3](https://github.com/vnghia/nghe/compare/v0.14.2...v0.14.3) (2026-10-06)


### Bug Fixes

* link with gcc_s instead of libunwind for gnu target ([#1160](https://github.com/vnghia/nghe/issues/1160)) ([1a57471](https://github.com/vnghia/nghe/commit/1a57471273a75e6a6574eb2188323b26ee8643b3))

## [0.14.2](https://github.com/vnghia/nghe/compare/v0.14.1...v0.14.2) (2026-10-04)


### Bug Fixes

* use llvm to build native deps ([#1155](https://github.com/vnghia/nghe/issues/1155)) ([b6d0ed1](https://github.com/vnghia/nghe/commit/b6d0ed192c0c5b1d3e77a8d805ed49cea2add159))

## [0.14.1](https://github.com/vnghia/nghe/compare/v0.14.0...v0.14.1) (2026-10-03)


### Bug Fixes

* **ci:** docker tag is wrong for manually triggered ([#1151](https://github.com/vnghia/nghe/issues/1151)) ([c35f17b](https://github.com/vnghia/nghe/commit/c35f17b81c9bd15e88339755f4c5a192a8cd05f7))

## [0.14.0](https://github.com/vnghia/nghe/compare/v0.13.0...v0.14.0) (2026-10-03)


### ⚠ BREAKING CHANGES

* rename nghe-backend to nghe ([#1125](https://github.com/vnghia/nghe/issues/1125))

### Features

* add immutable release ([#1138](https://github.com/vnghia/nghe/issues/1138)) ([70f29ca](https://github.com/vnghia/nghe/commit/70f29ca1a8c25b886decc0787022a0b342f27054))
* support build reproducible release binary ([#1135](https://github.com/vnghia/nghe/issues/1135)) ([4b7b7ba](https://github.com/vnghia/nghe/commit/4b7b7ba6813644f859b1488c5266093ba111c033))


### Code Refactoring

* rename nghe-backend to nghe ([#1125](https://github.com/vnghia/nghe/issues/1125)) ([497f49a](https://github.com/vnghia/nghe/commit/497f49a9e6d96f03cdde91150278ce679ea038e5))

## [0.13.0](https://github.com/vnghia/nghe/compare/v0.12.3...v0.13.0) (2026-09-26)


### ⚠ BREAKING CHANGES

* **api:** merge internal endpoint to normal endpoint ([#1121](https://github.com/vnghia/nghe/issues/1121))

### Features

* **api:** merge internal endpoint to normal endpoint ([#1121](https://github.com/vnghia/nghe/issues/1121)) ([7a65aa4](https://github.com/vnghia/nghe/commit/7a65aa421fd789bd2447cb1f337a08ca1cad1f3d))


### Bug Fixes

* **backend/extract:** remove redudant clone ([#1124](https://github.com/vnghia/nghe/issues/1124)) ([17ccf34](https://github.com/vnghia/nghe/commit/17ccf3459d4329dfaeb09b2413197129c0d79642))
* **deps:** migrate to darling for proc-macro ([#1117](https://github.com/vnghia/nghe/issues/1117)) ([3ca42b8](https://github.com/vnghia/nghe/commit/3ca42b8841e7a70b8e1db4fbe0c51c5ddce18d94))
* **deps:** update rust crate lofty to 0.25.0 ([#1063](https://github.com/vnghia/nghe/issues/1063)) ([d9e6ae7](https://github.com/vnghia/nghe/commit/d9e6ae7a17727ef23c1d3933904c8d62deb010d5))
* **deps:** update rust crate tower-http to 0.7.0 ([#1075](https://github.com/vnghia/nghe/issues/1075)) ([3a599f5](https://github.com/vnghia/nghe/commit/3a599f55cac4fd7460b467a8a4d85d6ffc698fbe))

## [0.12.3](https://github.com/vnghia/nghe/compare/v0.12.2...v0.12.3) (2026-09-20)


### Bug Fixes

* **ci:** upload-release need git ([#1114](https://github.com/vnghia/nghe/issues/1114)) ([d5a9a31](https://github.com/vnghia/nghe/commit/d5a9a313485445d58441661954cefa3e940b64a1))

## [0.12.2](https://github.com/vnghia/nghe/compare/v0.12.1...v0.12.2) (2026-09-20)


### Bug Fixes

* **ci:** macos build artifact name ([#1112](https://github.com/vnghia/nghe/issues/1112)) ([7dcae03](https://github.com/vnghia/nghe/commit/7dcae03bf1b1cc2b90ae14ca7c084c96fa562e2f))

## [0.12.1](https://github.com/vnghia/nghe/compare/v0.12.0...v0.12.1) (2026-09-20)


### Bug Fixes

* **ci:** build with correct profile ([#1110](https://github.com/vnghia/nghe/issues/1110)) ([8c4ee2a](https://github.com/vnghia/nghe/commit/8c4ee2a91b2cd92efcb096335f94ab23d4954930))

## [0.12.0](https://github.com/vnghia/nghe/compare/v0.11.0...v0.12.0) (2026-09-20)


### Features

* **ci:** switch to nix for native dependencies ([#1064](https://github.com/vnghia/nghe/issues/1064)) ([d61fb78](https://github.com/vnghia/nghe/commit/d61fb787a21c41a58dbe830fa4db5cd21ecb3d3f))
* **ci:** use release-plz ([#1066](https://github.com/vnghia/nghe/issues/1066)) ([0d0638b](https://github.com/vnghia/nghe/commit/0d0638b1999c79d4cfbe52650a0f0bafe98ad1cf))


### Bug Fixes

* **ci:** correct package name ([09be13a](https://github.com/vnghia/nghe/commit/09be13ad7eb01cad1887620d2bd37ccb2ad0142f))
* **ci:** finalize release pipeline ([#1107](https://github.com/vnghia/nghe/issues/1107)) ([a3e4174](https://github.com/vnghia/nghe/commit/a3e41746652fd0c21a9f20c6a156365523e8507c))
* **ci:** fix ccbin path ([#1106](https://github.com/vnghia/nghe/issues/1106)) ([148010c](https://github.com/vnghia/nghe/commit/148010c2977a1a43e4c78e12bd2cab7126944717))
* **ci:** no manual rustc target ([#1069](https://github.com/vnghia/nghe/issues/1069)) ([690867b](https://github.com/vnghia/nghe/commit/690867bff62d0fecef86f3ce88b2649ac28e7daa))
* **ci:** update release-please manifest and config ([fce79d2](https://github.com/vnghia/nghe/commit/fce79d20b5b3d5d02a72a52f0a99041f80fe5a88))
* **ci:** use release-please ([2cc299e](https://github.com/vnghia/nghe/commit/2cc299e7b9f7719ac90be4cf7dfabbc323988ee8))
* **ci:** use repository owner instead of actor ([#1020](https://github.com/vnghia/nghe/issues/1020)) ([3012916](https://github.com/vnghia/nghe/commit/301291665d1b1c89f7ce99779485dadef30ab1bb))
* **ci:** use version group to release ([#1067](https://github.com/vnghia/nghe/issues/1067)) ([aeb9192](https://github.com/vnghia/nghe/commit/aeb919237393862bd0081ee7cfdeaa04a37e70ad))
* **deps:** update rust crate diesel-async to 0.8.0 ([#1056](https://github.com/vnghia/nghe/issues/1056)) ([089854f](https://github.com/vnghia/nghe/commit/089854fba1bf1b66721fae6a70601b0eac7811df))
* **deps:** update rust crate diesel-async to 0.9.0 ([#1074](https://github.com/vnghia/nghe/issues/1074)) ([98005b7](https://github.com/vnghia/nghe/commit/98005b784067312b59705ef7dbe7ac58d84e2211))
* **deps:** update rust crate lofty to 0.23.0 ([#986](https://github.com/vnghia/nghe/issues/986)) ([a98d90e](https://github.com/vnghia/nghe/commit/a98d90e5df51c044f042caab2ba956d1ce84c5c5))
* **deps:** update rust crate rspotify to 0.16.0 ([#1057](https://github.com/vnghia/nghe/issues/1057)) ([cea6007](https://github.com/vnghia/nghe/commit/cea600787522d13c57f8f773451a181298cbcce0))
* **lint:** fix lint ([#1065](https://github.com/vnghia/nghe/issues/1065)) ([24ba296](https://github.com/vnghia/nghe/commit/24ba296f22ef87cfbf21f84e353b3c87ce87c29e))
* **nix:** more freely cross configure ([#1070](https://github.com/vnghia/nghe/issues/1070)) ([2a2a11a](https://github.com/vnghia/nghe/commit/2a2a11a83520fe54e47ff6d40edb9a0e26cdbac5))
