# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.17.0](https://github.com/mbrobbel/narrow/compare/narrow-v0.16.0...narrow-v0.17.0) - 2026-12-22

### Added

- [**breaking**] allow opaque storage in FixedSizePrimitive and Boolean ([#892](https://github.com/mbrobbel/narrow/pull/892))
- [**breaking**] allow opaque storage in Bitmap, Validity and Flatten ([#890](https://github.com/mbrobbel/narrow/pull/890))
- add CUDA device storage for Narrow arrays ([#888](https://github.com/mbrobbel/narrow/pull/888))
- [**breaking**] separate array storage from host access ([#885](https://github.com/mbrobbel/narrow/pull/885))
- implement Copy for arrays with copyable storage ([#884](https://github.com/mbrobbel/narrow/pull/884))
- [**breaking**] support custom allocators for Vec and Box buffers ([#867](https://github.com/mbrobbel/narrow/pull/867))
- [**breaking**] report reservation failures as TryReserveError ([#858](https://github.com/mbrobbel/narrow/pull/858))
- add panicking `from_parts` constructors ([#822](https://github.com/mbrobbel/narrow/pull/822))
- [**breaking**] name slice collection view iterators ([#821](https://github.com/mbrobbel/narrow/pull/821))
- add null layout for unit types ([#818](https://github.com/mbrobbel/narrow/pull/818))
- implement `Clone` for some collections ([#810](https://github.com/mbrobbel/narrow/pull/810))
- support optional validity bitmaps ([#618](https://github.com/mbrobbel/narrow/pull/618))
- export primitive arrays through Arrow C data ([#558](https://github.com/mbrobbel/narrow/pull/558))
- add Arrow C data ABI crate ([#557](https://github.com/mbrobbel/narrow/pull/557))
- expose backing memory ([#556](https://github.com/mbrobbel/narrow/pull/556))
- allocate variable layouts with handles ([#548](https://github.com/mbrobbel/narrow/pull/548))
- add fallible collection mutation ([#547](https://github.com/mbrobbel/narrow/pull/547))
- allocate fixed layouts with handles ([#546](https://github.com/mbrobbel/narrow/pull/546))
- allocate bitmap and flatten with handles ([#545](https://github.com/mbrobbel/narrow/pull/545))
- add allocator-aware construction ([#544](https://github.com/mbrobbel/narrow/pull/544))
- add `Offsets::try_from_parts` and `into_parts` ([#532](https://github.com/mbrobbel/narrow/pull/532))
- add `Flatten::try_from_parts` and `into_parts` ([#533](https://github.com/mbrobbel/narrow/pull/533))
- add `Validity::try_from_parts` and `into_parts` ([#531](https://github.com/mbrobbel/narrow/pull/531))
- add `Bitmap::try_from_parts` and `into_parts` ([#541](https://github.com/mbrobbel/narrow/pull/541))
- add `CollectionRealloc::truncate` ([#539](https://github.com/mbrobbel/narrow/pull/539))
- add `Array::from_buffer` and `into_buffer` ([#538](https://github.com/mbrobbel/narrow/pull/538))
- add `VariableSizeList::from_buffer` and `into_buffer` ([#537](https://github.com/mbrobbel/narrow/pull/537))
- add `FixedSizeList::from_buffer` and `into_buffer` ([#536](https://github.com/mbrobbel/narrow/pull/536))
- add `Boolean::from_buffer` and `into_buffer` ([#535](https://github.com/mbrobbel/narrow/pull/535))
- add `FixedSizePrimitive::from_buffer` and `into_buffer` ([#534](https://github.com/mbrobbel/narrow/pull/534))
- add `Boolean` layout ([#524](https://github.com/mbrobbel/narrow/pull/524))
- use rust 1.91 for strict ops, mark no_std ([#470](https://github.com/mbrobbel/narrow/pull/470))
- add `FixedSizeList` layout ([#460](https://github.com/mbrobbel/narrow/pull/460))
- add `Flatten` collection ([#459](https://github.com/mbrobbel/narrow/pull/459))
- `Collection::View` is `Copy` and `Collection::IntoIter` is `ExactSizeIterator` ([#458](https://github.com/mbrobbel/narrow/pull/458))
- `VariableSizeList` layout ([#456](https://github.com/mbrobbel/narrow/pull/456))
- `Layout` and `Array` ([#455](https://github.com/mbrobbel/narrow/pull/455))
- [**breaking**] introduce `Offsets` abstraction ([#447](https://github.com/mbrobbel/narrow/pull/447))
- [**breaking**] refactor collection trait ([#445](https://github.com/mbrobbel/narrow/pull/445))
- `Nullability` trait and `Validity` for nullable data ([#406](https://github.com/mbrobbel/narrow/pull/406))
- add `Bitmap` collection ([#403](https://github.com/mbrobbel/narrow/pull/403))
- add `Buffer` traits ([#389](https://github.com/mbrobbel/narrow/pull/389))
- `Collection` trait ([#386](https://github.com/mbrobbel/narrow/pull/386))
- reuse validated Arrow schemas ([#630](https://github.com/mbrobbel/narrow/pull/630))
- borrow nullable variable-size lists ([#629](https://github.com/mbrobbel/narrow/pull/629))
- borrow nullable Boolean arrays ([#628](https://github.com/mbrobbel/narrow/pull/628))
- borrow nullable fixed-size lists ([#627](https://github.com/mbrobbel/narrow/pull/627))
- borrow nullable primitive arrays ([#626](https://github.com/mbrobbel/narrow/pull/626))
- borrow VariableSizeList arrays from Arrow C data ([#616](https://github.com/mbrobbel/narrow/pull/616))
- borrow FixedSizeList arrays from Arrow C data ([#615](https://github.com/mbrobbel/narrow/pull/615))
- borrow Boolean arrays from Arrow C data ([#614](https://github.com/mbrobbel/narrow/pull/614))
- borrow primitive arrays from Arrow C data ([#611](https://github.com/mbrobbel/narrow/pull/611))
- export nullable VariableSizeList arrays ([#610](https://github.com/mbrobbel/narrow/pull/610))
- export VariableSizeList arrays ([#609](https://github.com/mbrobbel/narrow/pull/609))
- export nullable FixedSizeList arrays ([#607](https://github.com/mbrobbel/narrow/pull/607))
- export FixedSizeList arrays ([#602](https://github.com/mbrobbel/narrow/pull/602))
- export nullable Boolean arrays ([#580](https://github.com/mbrobbel/narrow/pull/580))
- export nullable primitive arrays ([#579](https://github.com/mbrobbel/narrow/pull/579))
- reject non-zero Arrow array offsets ([#578](https://github.com/mbrobbel/narrow/pull/578))
- export `Boolean` arrays through Arrow C data ([#577](https://github.com/mbrobbel/narrow/pull/577))
- Implement `IntoIterator` for `VariableSizeListArray` ([#186](https://github.com/mbrobbel/narrow/pull/186))
- implement `IntoIterator` for `UnionArray` ([#184](https://github.com/mbrobbel/narrow/pull/184))
- [**breaking**] fix `union` array `arrow-rs` conversion ([#166](https://github.com/mbrobbel/narrow/pull/166))

### Fixed

- tie OffsetView's inner views and iterators to the collection ([#868](https://github.com/mbrobbel/narrow/pull/868))
- check exported buffers against the array instead of trusting Buffer ([#852](https://github.com/mbrobbel/narrow/pull/852))
- [**breaking**] only implement Default for empty-by-default storage ([#847](https://github.com/mbrobbel/narrow/pull/847))
- drop partial `Flatten` groups before extending ([#845](https://github.com/mbrobbel/narrow/pull/845))
- avoid overflow in BitmapIter::fold near usize::MAX ([#844](https://github.com/mbrobbel/narrow/pull/844))
- [**breaking**] report large offsets correctly in `OffsetsError` ([#842](https://github.com/mbrobbel/narrow/pull/842))
- derive offsets from appended data in Offsets::extend ([#841](https://github.com/mbrobbel/narrow/pull/841))
- reserve size_hint lower bound when collecting ([#840](https://github.com/mbrobbel/narrow/pull/840))
- build on targets without atomic pointers ([#839](https://github.com/mbrobbel/narrow/pull/839))
- return None from offset views on index overflow ([#838](https://github.com/mbrobbel/narrow/pull/838))
- return `None` from `Flatten::view` for out-of-bounds indices ([#805](https://github.com/mbrobbel/narrow/pull/805))
- disambiguate allocator doctests for Miri ([#749](https://github.com/mbrobbel/narrow/pull/749))
- seal supported traits explicitly ([#712](https://github.com/mbrobbel/narrow/pull/712))
- clippy complexity warning about unused lifetime ([#675](https://github.com/mbrobbel/narrow/pull/675))
- preserve transparent extension behavior ([#550](https://github.com/mbrobbel/narrow/pull/550))
- round bitmap capacity without saturation ([#543](https://github.com/mbrobbel/narrow/pull/543))
- keep `Validity` consistent across panicking extensions ([#526](https://github.com/mbrobbel/narrow/pull/526))
- reconcile trailing data in `Offsets::extend` ([#540](https://github.com/mbrobbel/narrow/pull/540))
- make `Bitmap::extend` panic-safe ([#525](https://github.com/mbrobbel/narrow/pull/525))
- include buffered bits in `BitUnpacked::size_hint` ([#522](https://github.com/mbrobbel/narrow/pull/522))
- clippy warning, use usize instead
- `Bitmap::bit_index` method
- narrow-derive version after merge
- collection lifetime for asview impl of slice
- keep exported storage alive for moved child arrays ([#848](https://github.com/mbrobbel/narrow/pull/848))
- don't read offsets buffer of empty imported lists ([#843](https://github.com/mbrobbel/narrow/pull/843))
- [**breaking**] require thread-safe storage to export arrays ([#846](https://github.com/mbrobbel/narrow/pull/846))
- follow Arrow C Data metadata semantics ([#625](https://github.com/mbrobbel/narrow/pull/625))
- update msrv in `README` to `1.67.0`
- update msrv in README to 1.66.0

### Other

- *(deps)* bump the nix group with 2 updates ([#887](https://github.com/mbrobbel/narrow/pull/887))
- *(deps)* bump taiki-e/install-action from 2.90.12 to 2.90.19 in the github-actions group ([#886](https://github.com/mbrobbel/narrow/pull/886))
- fill reserved Vec capacity in try_extend and try_from_iter_in ([#864](https://github.com/mbrobbel/narrow/pull/864))
- count packed bits per byte when building bitmaps ([#870](https://github.com/mbrobbel/narrow/pull/870))
- validate offsets with a branch-free blocked pre-check ([#869](https://github.com/mbrobbel/narrow/pull/869))
- [**breaking**] specialize owned iteration over list rows ([#876](https://github.com/mbrobbel/narrow/pull/876))
- upload the Pages artifact in the rustdoc job ([#883](https://github.com/mbrobbel/narrow/pull/883))
- keep Validity build paths TrustedLen ([#866](https://github.com/mbrobbel/narrow/pull/866))
- drop the crates.io token from the release PR job ([#860](https://github.com/mbrobbel/narrow/pull/860))
- *(deps)* bump the github-actions group with 3 updates ([#881](https://github.com/mbrobbel/narrow/pull/881))
- *(deps)* bump the nix group with 2 updates ([#882](https://github.com/mbrobbel/narrow/pull/882))
- *(deps)* bump the nix group with 2 updates ([#880](https://github.com/mbrobbel/narrow/pull/880))
- *(deps)* bump taiki-e/install-action from 2.90.6 to 2.90.10 in the github-actions group ([#879](https://github.com/mbrobbel/narrow/pull/879))
- *(deps)* bump the nix group with 2 updates ([#878](https://github.com/mbrobbel/narrow/pull/878))
- *(deps)* bump the github-actions group with 2 updates ([#877](https://github.com/mbrobbel/narrow/pull/877))
- override fold and nth on the offset iterators ([#865](https://github.com/mbrobbel/narrow/pull/865))
- collect and fold SliceIntoIter over the remaining slice ([#863](https://github.com/mbrobbel/narrow/pull/863))
- update dependencies weekly with grouping and cooldowns ([#862](https://github.com/mbrobbel/narrow/pull/862))
- add check jobs to require and name jobs consistently ([#875](https://github.com/mbrobbel/narrow/pull/875))
- *(deps)* bump rust-overlay from `84edd48` to `5b87ee0` ([#874](https://github.com/mbrobbel/narrow/pull/874))
- *(deps)* bump taiki-e/install-action from 2.90.3 to 2.90.4 ([#873](https://github.com/mbrobbel/narrow/pull/873))
- check x86_64 and i686 and run Miri on more targets ([#859](https://github.com/mbrobbel/narrow/pull/859))
- pin dtolnay/rust-toolchain to a master SHA with explicit toolchains ([#861](https://github.com/mbrobbel/narrow/pull/861))
- [**breaking**] raise the minimum supported Rust version to 1.100 ([#857](https://github.com/mbrobbel/narrow/pull/857))
- *(deps)* bump nixpkgs from `4fe25e1` to `2074cc6` ([#871](https://github.com/mbrobbel/narrow/pull/871))
- *(deps)* bump rust-overlay from `89750a2` to `84edd48` ([#872](https://github.com/mbrobbel/narrow/pull/872))
- [**breaking**] guarantee that Offsets keeps its offsets sorted ([#856](https://github.com/mbrobbel/narrow/pull/856))
- *(deps)* bump rust-overlay from `b705383` to `89750a2` ([#855](https://github.com/mbrobbel/narrow/pull/855))
- *(deps)* bump rust-overlay from `51c6dc4` to `b705383` ([#854](https://github.com/mbrobbel/narrow/pull/854))
- *(deps)* bump rust-overlay from `d3fe742` to `51c6dc4` ([#851](https://github.com/mbrobbel/narrow/pull/851))
- *(deps)* bump taiki-e/install-action from 2.90.2 to 2.90.3 ([#850](https://github.com/mbrobbel/narrow/pull/850))
- *(deps)* bump rust-overlay from `74cebce` to `d3fe742` ([#836](https://github.com/mbrobbel/narrow/pull/836))
- *(deps)* bump nixpkgs from `6dadaf4` to `4fe25e1` ([#837](https://github.com/mbrobbel/narrow/pull/837))
- *(deps)* bump rust-overlay from `6b29b8e` to `74cebce` ([#834](https://github.com/mbrobbel/narrow/pull/834))
- *(deps)* bump nixpkgs from `5c9de89` to `6dadaf4` ([#835](https://github.com/mbrobbel/narrow/pull/835))
- *(deps)* bump taiki-e/install-action from 2.89.1 to 2.90.2 ([#833](https://github.com/mbrobbel/narrow/pull/833))
- *(deps)* bump rust-overlay from `c85ccd3` to `6b29b8e` ([#829](https://github.com/mbrobbel/narrow/pull/829))
- *(deps)* bump nixpkgs from `d357a2b` to `5c9de89` ([#828](https://github.com/mbrobbel/narrow/pull/828))
- *(deps)* bump taiki-e/install-action from 2.89.0 to 2.89.1 ([#827](https://github.com/mbrobbel/narrow/pull/827))
- *(deps)* bump release-plz/action from 0.5.147 to 0.5.148 ([#826](https://github.com/mbrobbel/narrow/pull/826))
- *(deps)* bump rust-overlay from `6ecf534` to `c85ccd3` ([#825](https://github.com/mbrobbel/narrow/pull/825))
- *(deps)* bump nixpkgs from `885ba4d` to `d357a2b` ([#824](https://github.com/mbrobbel/narrow/pull/824))
- *(deps)* bump taiki-e/install-action from 2.88.1 to 2.89.0 ([#823](https://github.com/mbrobbel/narrow/pull/823))
- *(deps)* bump rust-overlay from `96a0986` to `6ecf534` ([#820](https://github.com/mbrobbel/narrow/pull/820))
- *(deps)* bump nixpkgs from `db379a5` to `885ba4d` ([#819](https://github.com/mbrobbel/narrow/pull/819))
- [**breaking**] iterate owned OffsetView values over the child data directly ([#817](https://github.com/mbrobbel/narrow/pull/817))
- drop sccache from the release PR job ([#816](https://github.com/mbrobbel/narrow/pull/816))
- *(deps)* bump nixpkgs from `d3b13ad` to `e62746b` ([#809](https://github.com/mbrobbel/narrow/pull/809))
- *(deps)* bump rust-overlay from `c7e9d51` to `96a0986` ([#808](https://github.com/mbrobbel/narrow/pull/808))
- only smoke-test benchmarks under `cargo test` ([#814](https://github.com/mbrobbel/narrow/pull/814))
- [**breaking**] reject a zero `Flatten` chunk size at compile time ([#811](https://github.com/mbrobbel/narrow/pull/811))
- [**breaking**] improve `Offsets` iterators ([#813](https://github.com/mbrobbel/narrow/pull/813))
- run Miri only on `narrow-ffi` ([#812](https://github.com/mbrobbel/narrow/pull/812))
- *(deps)* bump taiki-e/install-action from 2.87.32 to 2.88.1 ([#807](https://github.com/mbrobbel/narrow/pull/807))
- make `ValidityBitmap::is_valid` total instead of expecting matching lengths ([#806](https://github.com/mbrobbel/narrow/pull/806))
- make Offsets::truncate total instead of expecting an offset ([#804](https://github.com/mbrobbel/narrow/pull/804))
- [**breaking**] faster bitmap counting, predicates, iteration and construction ([#803](https://github.com/mbrobbel/narrow/pull/803))
- *(deps)* bump rust-overlay from `0d05759` to `c7e9d51` ([#802](https://github.com/mbrobbel/narrow/pull/802))
- *(deps)* bump release-plz/action from 0.5.146 to 0.5.147 ([#801](https://github.com/mbrobbel/narrow/pull/801))
- *(deps)* bump taiki-e/install-action from 2.87.31 to 2.87.32 ([#798](https://github.com/mbrobbel/narrow/pull/798))
- *(deps)* bump nixpkgs from `5adc508` to `d3b13ad` ([#799](https://github.com/mbrobbel/narrow/pull/799))
- *(deps)* bump rust-overlay from `5b9f119` to `0d05759` ([#800](https://github.com/mbrobbel/narrow/pull/800))
- *(deps)* bump rust-overlay from `b0829a2` to `5b9f119` ([#795](https://github.com/mbrobbel/narrow/pull/795))
- *(deps)* bump release-plz/action from 0.5.145 to 0.5.146 ([#794](https://github.com/mbrobbel/narrow/pull/794))
- *(deps)* bump rust-overlay from `5424e1e` to `b0829a2` ([#793](https://github.com/mbrobbel/narrow/pull/793))
- *(deps)* bump release-plz/action from 0.5.143 to 0.5.145 ([#792](https://github.com/mbrobbel/narrow/pull/792))
- *(deps)* bump taiki-e/install-action from 2.87.29 to 2.87.31 ([#791](https://github.com/mbrobbel/narrow/pull/791))
- *(deps)* bump release-plz/action from 0.5.141 to 0.5.143 ([#787](https://github.com/mbrobbel/narrow/pull/787))
- *(deps)* bump taiki-e/install-action from 2.87.28 to 2.87.29 ([#781](https://github.com/mbrobbel/narrow/pull/781))
- *(deps)* bump nixpkgs from `8edc0c7` to `e513db7` ([#789](https://github.com/mbrobbel/narrow/pull/789))
- *(deps)* bump rust-overlay from `c1cfa7a` to `5424e1e` ([#790](https://github.com/mbrobbel/narrow/pull/790))
- *(deps)* bump actions/create-github-app-token from 3.2.0 to 3.3.0 ([#777](https://github.com/mbrobbel/narrow/pull/777))
- *(deps)* bump taiki-e/install-action from 2.87.21 to 2.87.28 ([#771](https://github.com/mbrobbel/narrow/pull/771))
- *(deps)* bump nixpkgs from `aa48d34` to `8edc0c7` ([#774](https://github.com/mbrobbel/narrow/pull/774))
- *(deps)* bump rust-overlay from `e600293` to `c1cfa7a` ([#776](https://github.com/mbrobbel/narrow/pull/776))
- *(deps)* bump release-plz/action from 0.5.139 to 0.5.141 ([#772](https://github.com/mbrobbel/narrow/pull/772))
- *(deps)* bump actions/download-artifact from 8.0.1 to 8.0.2 ([#770](https://github.com/mbrobbel/narrow/pull/770))
- *(deps)* bump actions/upload-artifact from 7.0.1 to 7.0.2 ([#773](https://github.com/mbrobbel/narrow/pull/773))
- *(deps)* bump nixpkgs from `8d5d270` to `8c6b395` ([#767](https://github.com/mbrobbel/narrow/pull/767))
- *(deps)* bump rust-overlay from `edea2d6` to `e600293` ([#766](https://github.com/mbrobbel/narrow/pull/766))
- *(deps)* bump nixpkgs from `74435dc` to `8d5d270` ([#750](https://github.com/mbrobbel/narrow/pull/750))
- *(deps)* bump rust-overlay from `4e9bb05` to `edea2d6` ([#751](https://github.com/mbrobbel/narrow/pull/751))
- *(deps)* bump rust-overlay from `f60c1b5` to `4e9bb05` ([#748](https://github.com/mbrobbel/narrow/pull/748))
- *(deps)* bump nixpkgs from `a831408` to `74435dc` ([#747](https://github.com/mbrobbel/narrow/pull/747))
- *(deps)* bump taiki-e/install-action from 2.87.6 to 2.87.21 ([#746](https://github.com/mbrobbel/narrow/pull/746))
- *(deps)* bump release-plz/action from 0.5.138 to 0.5.139 ([#733](https://github.com/mbrobbel/narrow/pull/733))
- *(deps)* bump codecov/codecov-action from 7.1.0 to 7.1.1 ([#729](https://github.com/mbrobbel/narrow/pull/729))
- *(deps)* bump release-plz/action from 0.5.137 to 0.5.138 ([#728](https://github.com/mbrobbel/narrow/pull/728))
- *(deps)* bump codecov/codecov-action from 7.0.0 to 7.1.0 ([#722](https://github.com/mbrobbel/narrow/pull/722))
- *(deps)* bump release-plz/action from 0.5.136 to 0.5.137 ([#719](https://github.com/mbrobbel/narrow/pull/719))
- *(deps)* bump release-plz/action from 0.5.134 to 0.5.136 ([#713](https://github.com/mbrobbel/narrow/pull/713))
- *(deps)* bump release-plz/action from 0.5.133 to 0.5.134 ([#709](https://github.com/mbrobbel/narrow/pull/709))
- *(deps)* bump taiki-e/install-action from 2.86.6 to 2.87.5 ([#698](https://github.com/mbrobbel/narrow/pull/698))
- *(deps)* bump release-plz/action from 0.5.131 to 0.5.132 ([#697](https://github.com/mbrobbel/narrow/pull/697))
- *(deps)* bump actions/deploy-pages from 5.0.0 to 5.0.1 ([#695](https://github.com/mbrobbel/narrow/pull/695))
- *(deps)* bump taiki-e/install-action from 2.86.5 to 2.86.6 ([#678](https://github.com/mbrobbel/narrow/pull/678))
- *(deps)* bump rust-overlay from `fd2ebb9` to `f60c1b5` ([#679](https://github.com/mbrobbel/narrow/pull/679))
- *(deps)* bump taiki-e/install-action from 2.86.3 to 2.86.5 ([#676](https://github.com/mbrobbel/narrow/pull/676))
- *(deps)* bump rust-overlay from `89abdfd` to `fd2ebb9` ([#677](https://github.com/mbrobbel/narrow/pull/677))
- *(deps)* bump nixpkgs from `7525d99` to `07e1d92` ([#674](https://github.com/mbrobbel/narrow/pull/674))
- *(deps)* bump rust-overlay from `471286a` to `b32685d` ([#673](https://github.com/mbrobbel/narrow/pull/673))
- *(deps)* bump mozilla-actions/sccache-action from 0.0.10 to 0.0.11 ([#636](https://github.com/mbrobbel/narrow/pull/636))
- *(deps)* bump taiki-e/install-action from 2.85.0 to 2.86.3 ([#672](https://github.com/mbrobbel/narrow/pull/672))
- *(deps)* bump nixpkgs from `421eebf` to `7525d99` ([#623](https://github.com/mbrobbel/narrow/pull/623))
- *(deps)* bump rust-overlay from `19a19f3` to `471286a` ([#624](https://github.com/mbrobbel/narrow/pull/624))
- materialize validity by byte ([#621](https://github.com/mbrobbel/narrow/pull/621))
- use popcount for validity null counts ([#620](https://github.com/mbrobbel/narrow/pull/620))
- *(deps)* bump taiki-e/install-action from 2.84.1 to 2.85.0 ([#619](https://github.com/mbrobbel/narrow/pull/619))
- *(deps)* bump nixpkgs from `a16c3fd` to `421eebf` ([#542](https://github.com/mbrobbel/narrow/pull/542))
- use rust-overlay for Nix toolchains ([#617](https://github.com/mbrobbel/narrow/pull/617))
- deploy workspace crate documentation ([#613](https://github.com/mbrobbel/narrow/pull/613))
- *(deps)* bump taiki-e/install-action from 2.83.2 to 2.84.1 ([#612](https://github.com/mbrobbel/narrow/pull/612))
- explain bitmap reference design ([#597](https://github.com/mbrobbel/narrow/pull/597))
- explain physical child design ([#596](https://github.com/mbrobbel/narrow/pull/596))
- explain variable-size layout design ([#595](https://github.com/mbrobbel/narrow/pull/595))
- explain fixed-size layout design ([#594](https://github.com/mbrobbel/narrow/pull/594))
- explain boolean layout design ([#593](https://github.com/mbrobbel/narrow/pull/593))
- explain array design ([#592](https://github.com/mbrobbel/narrow/pull/592))
- explain layout trait design ([#591](https://github.com/mbrobbel/narrow/pull/591))
- explain offset design ([#590](https://github.com/mbrobbel/narrow/pull/590))
- explain validity design ([#589](https://github.com/mbrobbel/narrow/pull/589))
- explain nullability design ([#588](https://github.com/mbrobbel/narrow/pull/588))
- explain bitmap design ([#587](https://github.com/mbrobbel/narrow/pull/587))
- explain flattening design ([#586](https://github.com/mbrobbel/narrow/pull/586))
- [**breaking**] remove obsolete crate features ([#608](https://github.com/mbrobbel/narrow/pull/608))
- explain collection view design ([#585](https://github.com/mbrobbel/narrow/pull/585))
- migrate coverage to cargo-llvm-cov ([#604](https://github.com/mbrobbel/narrow/pull/604))
- explain collection design ([#584](https://github.com/mbrobbel/narrow/pull/584))
- restore ARM runners for release jobs ([#605](https://github.com/mbrobbel/narrow/pull/605))
- explain buffer design ([#583](https://github.com/mbrobbel/narrow/pull/583))
- explain fixed-size design ([#582](https://github.com/mbrobbel/narrow/pull/582))
- scope build caches to effective jobs ([#601](https://github.com/mbrobbel/narrow/pull/601))
- explain length design ([#581](https://github.com/mbrobbel/narrow/pull/581))
- add bitmap reference examples ([#575](https://github.com/mbrobbel/narrow/pull/575))
- add child reference examples ([#574](https://github.com/mbrobbel/narrow/pull/574))
- add variable-size layout examples ([#573](https://github.com/mbrobbel/narrow/pull/573))
- add fixed-size layout examples ([#572](https://github.com/mbrobbel/narrow/pull/572))
- add Boolean layout examples ([#571](https://github.com/mbrobbel/narrow/pull/571))
- add array examples ([#570](https://github.com/mbrobbel/narrow/pull/570))
- add layout trait examples ([#569](https://github.com/mbrobbel/narrow/pull/569))
- add offset examples ([#568](https://github.com/mbrobbel/narrow/pull/568))
- add validity examples ([#567](https://github.com/mbrobbel/narrow/pull/567))
- add nullability examples ([#566](https://github.com/mbrobbel/narrow/pull/566))
- add bitmap examples ([#565](https://github.com/mbrobbel/narrow/pull/565))
- add flatten collection examples ([#564](https://github.com/mbrobbel/narrow/pull/564))
- add view conversion examples ([#563](https://github.com/mbrobbel/narrow/pull/563))
- add collection examples ([#562](https://github.com/mbrobbel/narrow/pull/562))
- add buffer examples ([#561](https://github.com/mbrobbel/narrow/pull/561))
- add fixed-size examples ([#560](https://github.com/mbrobbel/narrow/pull/560))
- add length examples ([#559](https://github.com/mbrobbel/narrow/pull/559))
- [**breaking**] split layout and array item ([#555](https://github.com/mbrobbel/narrow/pull/555))
- allocate collections in a fixed arena ([#554](https://github.com/mbrobbel/narrow/pull/554))
- harden workflow permissions ([#553](https://github.com/mbrobbel/narrow/pull/553))
- make allocator-aware allocation the foundation ([#549](https://github.com/mbrobbel/narrow/pull/549))
- *(deps)* bump nixpkgs from `472e442` to `a16c3fd` ([#528](https://github.com/mbrobbel/narrow/pull/528))
- document offset types ([#529](https://github.com/mbrobbel/narrow/pull/529))
- *(deps)* bump actions/checkout from 7.0.0 to 7.0.1 ([#527](https://github.com/mbrobbel/narrow/pull/527))
- bound-minimal `Debug` impls for list layouts ([#523](https://github.com/mbrobbel/narrow/pull/523))
- cache Miri sysroot ([#521](https://github.com/mbrobbel/narrow/pull/521))
- use slim runners for release jobs ([#520](https://github.com/mbrobbel/narrow/pull/520))
- use slim runner for Pages deploy ([#519](https://github.com/mbrobbel/narrow/pull/519))
- cache cargo-docs-rs ([#518](https://github.com/mbrobbel/narrow/pull/518))
- scope sccache environment to build jobs ([#517](https://github.com/mbrobbel/narrow/pull/517))
- remove redundant stable check ([#516](https://github.com/mbrobbel/narrow/pull/516))
- cancel superseded test and docs runs ([#515](https://github.com/mbrobbel/narrow/pull/515))
- run coverage on main only ([#514](https://github.com/mbrobbel/narrow/pull/514))
- *(deps)* bump mozilla-actions/sccache-action from 0.0.9 to 0.0.10 ([#513](https://github.com/mbrobbel/narrow/pull/513))
- *(deps)* bump release-plz/action to v0.5.131 ([#512](https://github.com/mbrobbel/narrow/pull/512))
- *(deps)* bump actions/deploy-pages from 4.0.5 to 5.0.0 ([#511](https://github.com/mbrobbel/narrow/pull/511))
- add nix flake ([#510](https://github.com/mbrobbel/narrow/pull/510))
- *(deps)* bump codecov/codecov-action from 5.0.0 to 7.0.0 ([#507](https://github.com/mbrobbel/narrow/pull/507))
- *(deps)* bump actions/configure-pages from 5.0.0 to 6.0.0 ([#506](https://github.com/mbrobbel/narrow/pull/506))
- *(deps)* bump actions/create-github-app-token from 2.2.2 to 3.2.0 ([#508](https://github.com/mbrobbel/narrow/pull/508))
- *(deps)* bump actions/upload-pages-artifact from 4.0.0 to 5.0.0 ([#504](https://github.com/mbrobbel/narrow/pull/504))
- *(deps)* bump actions/checkout from 6.0.3 to 7.0.0 ([#505](https://github.com/mbrobbel/narrow/pull/505))
- use `ubuntu-26.04-arm` runners ([#509](https://github.com/mbrobbel/narrow/pull/509))
- reduce push trigger to main branch ([#503](https://github.com/mbrobbel/narrow/pull/503))
- remove gitattributes ([#502](https://github.com/mbrobbel/narrow/pull/502))
- Merge remote-tracking branch 'origin/main' into nnarrow
- Merge remote-tracking branch 'origin/main' into nnarrow
- Merge branch 'main' into nnarrow
- Merge branch 'main' into nnarrow
- Merge branch 'main' into nnarrow
- remove more outdated sources
- change `Collection` trait methods and bounds, change `Buffer` trait ([#452](https://github.com/mbrobbel/narrow/pull/452))
- remove nullabilty from offsets ([#448](https://github.com/mbrobbel/narrow/pull/448))
- [**breaking**] require `Collection::View` to impl `IntoOwned` ([#446](https://github.com/mbrobbel/narrow/pull/446))
- Merge branch 'main' into nnarrow
- Merge branch 'main' into nnarrow
- use associated type for item types in `Collection` ([#405](https://github.com/mbrobbel/narrow/pull/405))
- Merge branch 'main' into nnarrow
- new narrow
- [**breaking**] skip the offsets scan when exporting built-in storage ([#853](https://github.com/mbrobbel/narrow/pull/853))
- add Arrow export examples ([#598](https://github.com/mbrobbel/narrow/pull/598))
- split export layouts into modules ([#606](https://github.com/mbrobbel/narrow/pull/606))
- align narrow-ffi lints ([#603](https://github.com/mbrobbel/narrow/pull/603))
- [**breaking**] rust edition 2024 and msrv 1.85.1 ([#337](https://github.com/mbrobbel/narrow/pull/337))
- *(deps)* [**breaking**] bump `arrow` and `parquet` to `55` ([#383](https://github.com/mbrobbel/narrow/pull/383))
- some small README improvements ([#296](https://github.com/mbrobbel/narrow/pull/296))
- Simplified type signatures related to `ArrayType::Array` ([#269](https://github.com/mbrobbel/narrow/pull/269))
- add why section to `README` ([#177](https://github.com/mbrobbel/narrow/pull/177))
- Update MSRV in README.md
- Make a bit smaller and move title up
- Fix file permissions and add index page
- Fix link to the deployed docs of main
- Add bitmap buffer trait bound
- Compile using stable Rust
- Update README
- Remove bitvec dependency
- Migrate to 2021 edition
- Add logo
- Setup release workflow
- Update README.md
- Add NullArray and UnionArray
- Add string array wrapper
- Bump minimum supported Rust version to 1.53
- Add more Array types
- Add VariableSizeBinaryArray
- Add FixedSizeArray and BooleanArray
- Add Buffer, Bitmap, Nullable and Validity
- Update path to rustdoc output
- Add docs section to README
- Initial commit

## [0.16.0](https://github.com/mbrobbel/narrow/compare/narrow-v0.15.2...narrow-v0.16.0) - 2026-07-17

### Other

- *(deps)* [**breaking**] bump the arrow group across 1 directory with 5 updates ([#480](https://github.com/mbrobbel/narrow/pull/480))

## [0.15.2](https://github.com/mbrobbel/narrow/compare/narrow-v0.15.1...narrow-v0.15.2) - 2026-07-17

### Other

- *(deps)* bump quote from 1.0.42 to 1.0.43 ([#490](https://github.com/mbrobbel/narrow/pull/490))
- *(deps)* bump proc-macro2 from 1.0.103 to 1.0.105 ([#489](https://github.com/mbrobbel/narrow/pull/489))
- *(deps)* bump syn from 2.0.110 to 2.0.113 ([#488](https://github.com/mbrobbel/narrow/pull/488))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.118 to 0.5.127 ([#496](https://github.com/mbrobbel/narrow/pull/496))
- *(deps)* bump actions/download-artifact from 6.0.0 to 7.0.0 ([#485](https://github.com/mbrobbel/narrow/pull/485))
- *(deps)* bump actions/upload-artifact from 5 to 6 ([#484](https://github.com/mbrobbel/narrow/pull/484))
- *(deps)* bump actions/cache from 4 to 5 ([#483](https://github.com/mbrobbel/narrow/pull/483))
- *(deps)* bump uuid from 1.18.1 to 1.19.0 ([#481](https://github.com/mbrobbel/narrow/pull/481))
- *(deps)* bump rand from 0.9.2 to 0.9.3 ([#497](https://github.com/mbrobbel/narrow/pull/497))
- fix clippy warnings ([#498](https://github.com/mbrobbel/narrow/pull/498))
- *(deps)* bump bytes from 1.11.0 to 1.11.1 ([#493](https://github.com/mbrobbel/narrow/pull/493))
- *(deps)* bump actions/checkout from 5 to 6 ([#477](https://github.com/mbrobbel/narrow/pull/477))
- *(deps)* bump bytes from 1.10.1 to 1.11.0 ([#476](https://github.com/mbrobbel/narrow/pull/476))
- *(deps)* bump syn from 2.0.109 to 2.0.110 ([#475](https://github.com/mbrobbel/narrow/pull/475))
- *(deps)* bump quote from 1.0.41 to 1.0.42 ([#473](https://github.com/mbrobbel/narrow/pull/473))

## [0.15.1](https://github.com/mbrobbel/narrow/compare/narrow-v0.15.0...narrow-v0.15.1) - 2025-11-06

### Other

- *(deps)* bump syn from 2.0.108 to 2.0.109 ([#471](https://github.com/mbrobbel/narrow/pull/471))
- remove `clippy::string_to_string` (removed lint) ([#472](https://github.com/mbrobbel/narrow/pull/472))
- *(deps)* bump actions/upload-artifact from 4 to 5 ([#468](https://github.com/mbrobbel/narrow/pull/468))
- *(deps)* bump actions/download-artifact from 5.0.0 to 6.0.0 ([#467](https://github.com/mbrobbel/narrow/pull/467))

## [0.15.0](https://github.com/mbrobbel/narrow/compare/narrow-v0.14.2...narrow-v0.15.0) - 2025-10-27

### Other

- *(deps)* [**breaking**] bump the arrow group with 5 updates ([#462](https://github.com/mbrobbel/narrow/pull/462))

## [0.14.2](https://github.com/mbrobbel/narrow/compare/narrow-v0.14.1...narrow-v0.14.2) - 2025-10-27

### Other

- *(deps)* bump proc-macro2 from 1.0.101 to 1.0.103 ([#465](https://github.com/mbrobbel/narrow/pull/465))
- *(deps)* bump syn from 2.0.106 to 2.0.108 ([#463](https://github.com/mbrobbel/narrow/pull/463))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.117 to 0.5.118 ([#457](https://github.com/mbrobbel/narrow/pull/457))
- use sccache and cache cargo downloads ([#453](https://github.com/mbrobbel/narrow/pull/453))

## [0.14.1](https://github.com/mbrobbel/narrow/compare/narrow-v0.14.0...narrow-v0.14.1) - 2025-09-29

### Other

- *(deps)* bump quote from 1.0.40 to 1.0.41 ([#450](https://github.com/mbrobbel/narrow/pull/450))
- `doc_auto_cfg` is now `doc_cfg` ([#451](https://github.com/mbrobbel/narrow/pull/451))
- *(deps)* bump the arrow group with 5 updates ([#449](https://github.com/mbrobbel/narrow/pull/449))
- *(deps)* bump proc-macro-crate from 3.3.0 to 3.4.0 ([#444](https://github.com/mbrobbel/narrow/pull/444))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.116 to 0.5.117 ([#443](https://github.com/mbrobbel/narrow/pull/443))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.115 to 0.5.116 ([#442](https://github.com/mbrobbel/narrow/pull/442))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.113 to 0.5.115 ([#441](https://github.com/mbrobbel/narrow/pull/441))
- *(deps)* bump chrono from 0.4.41 to 0.4.42 ([#439](https://github.com/mbrobbel/narrow/pull/439))
- *(deps)* bump uuid from 1.18.0 to 1.18.1 ([#438](https://github.com/mbrobbel/narrow/pull/438))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.112 to 0.5.113 ([#437](https://github.com/mbrobbel/narrow/pull/437))
- *(deps)* bump the arrow group with 5 updates ([#435](https://github.com/mbrobbel/narrow/pull/435))

## [0.14.0](https://github.com/mbrobbel/narrow/compare/narrow-v0.13.3...narrow-v0.14.0) - 2025-08-24

### Other

- *(deps)* [**breaking**] bump the arrow group with 5 updates ([#420](https://github.com/mbrobbel/narrow/pull/420))

## [0.13.3](https://github.com/mbrobbel/narrow/compare/narrow-v0.13.2...narrow-v0.13.3) - 2025-08-24

### Other

- *(deps)* bump syn from 2.0.104 to 2.0.106 ([#431](https://github.com/mbrobbel/narrow/pull/431))
- *(deps)* bump proc-macro2 from 1.0.95 to 1.0.101 ([#429](https://github.com/mbrobbel/narrow/pull/429))
- fix clippy 1.89 warnings ([#433](https://github.com/mbrobbel/narrow/pull/433))
- *(deps)* bump macrotest from 1.1.0 to 1.2.0 ([#419](https://github.com/mbrobbel/narrow/pull/419))

## [0.13.2](https://github.com/mbrobbel/narrow/compare/narrow-v0.13.1...narrow-v0.13.2) - 2025-07-22

### Fixed

- add crates-io environment to pr job ([#415](https://github.com/mbrobbel/narrow/pull/415))

### Other

- add id-token permisison to release jobs ([#414](https://github.com/mbrobbel/narrow/pull/414))
- use trusted publishing for crates.io ([#413](https://github.com/mbrobbel/narrow/pull/413))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.108 to 0.5.109 ([#411](https://github.com/mbrobbel/narrow/pull/411))
- *(deps)* bump rand from 0.9.1 to 0.9.2 ([#410](https://github.com/mbrobbel/narrow/pull/410))

## [0.13.1](https://github.com/mbrobbel/narrow/compare/narrow-v0.13.0...narrow-v0.13.1) - 2025-06-30

### Other

- *(deps)* bump the arrow group with 5 updates ([#409](https://github.com/mbrobbel/narrow/pull/409))
- *(deps)* bump syn from 2.0.103 to 2.0.104 ([#408](https://github.com/mbrobbel/narrow/pull/408))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.107 to 0.5.108 ([#407](https://github.com/mbrobbel/narrow/pull/407))
- *(deps)* bump syn from 2.0.102 to 2.0.103 ([#404](https://github.com/mbrobbel/narrow/pull/404))
- *(deps)* bump syn from 2.0.101 to 2.0.102 ([#402](https://github.com/mbrobbel/narrow/pull/402))
- *(deps)* bump uuid from 1.16.0 to 1.17.0 ([#401](https://github.com/mbrobbel/narrow/pull/401))
- *(deps)* bump rustversion from 1.0.20 to 1.0.21 ([#400](https://github.com/mbrobbel/narrow/pull/400))
- *(deps)* bump criterion from 0.5.1 to 0.6.0 ([#398](https://github.com/mbrobbel/narrow/pull/398))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.106 to 0.5.107 ([#397](https://github.com/mbrobbel/narrow/pull/397))
- fix clippy 1.87 warnings ([#399](https://github.com/mbrobbel/narrow/pull/399))
- *(deps)* bump the arrow group with 5 updates ([#396](https://github.com/mbrobbel/narrow/pull/396))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.105 to 0.5.106 ([#395](https://github.com/mbrobbel/narrow/pull/395))
- *(deps)* bump chrono from 0.4.40 to 0.4.41 ([#394](https://github.com/mbrobbel/narrow/pull/394))
- *(deps)* bump syn from 2.0.100 to 2.0.101 ([#393](https://github.com/mbrobbel/narrow/pull/393))
- *(deps)* bump actions/download-artifact from 4.2.1 to 4.3.0 ([#392](https://github.com/mbrobbel/narrow/pull/392))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.104 to 0.5.105 ([#391](https://github.com/mbrobbel/narrow/pull/391))
- *(deps)* bump rand from 0.9.0 to 0.9.1 ([#390](https://github.com/mbrobbel/narrow/pull/390))
- *(deps)* bump proc-macro2 from 1.0.94 to 1.0.95 ([#387](https://github.com/mbrobbel/narrow/pull/387))

## [0.13.0](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.12...narrow-v0.13.0) - 2025-04-16

### Other

- [**breaking**] rust edition 2024 and msrv 1.85.1 ([#337](https://github.com/mbrobbel/narrow/pull/337))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.103 to 0.5.104 ([#384](https://github.com/mbrobbel/narrow/pull/384))
- *(deps)* [**breaking**] bump `arrow` and `parquet` to `55` ([#383](https://github.com/mbrobbel/narrow/pull/383))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.102 to 0.5.103 ([#381](https://github.com/mbrobbel/narrow/pull/381))
- *(deps)* bump actions/create-github-app-token from 1 to 2 ([#380](https://github.com/mbrobbel/narrow/pull/380))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.101 to 0.5.102 ([#379](https://github.com/mbrobbel/narrow/pull/379))
- *(deps)* bump the arrow group with 5 updates ([#377](https://github.com/mbrobbel/narrow/pull/377))
- *(deps)* bump once_cell from 1.21.2 to 1.21.3 ([#376](https://github.com/mbrobbel/narrow/pull/376))

## [0.12.12](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.11...narrow-v0.12.12) - 2025-03-28

### Other

- *(deps)* bump once_cell from 1.21.1 to 1.21.2 ([#375](https://github.com/mbrobbel/narrow/pull/375))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.100 to 0.5.101 ([#373](https://github.com/mbrobbel/narrow/pull/373))

## [0.12.11](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.10...narrow-v0.12.11) - 2025-03-24

### Other

- *(deps)* bump the arrow group with 3 updates ([#371](https://github.com/mbrobbel/narrow/pull/371))

## [0.12.10](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.9...narrow-v0.12.10) - 2025-03-22

### Other

- *(deps)* bump the arrow group with 2 updates ([#370](https://github.com/mbrobbel/narrow/pull/370))
- *(deps)* bump actions/download-artifact from 4.2.0 to 4.2.1 ([#369](https://github.com/mbrobbel/narrow/pull/369))
- *(deps)* bump actions/download-artifact from 4.1.9 to 4.2.0 ([#368](https://github.com/mbrobbel/narrow/pull/368))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.99 to 0.5.100 ([#366](https://github.com/mbrobbel/narrow/pull/366))

## [0.12.9](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.8...narrow-v0.12.9) - 2025-03-17

### Fixed

- *(derive)* use fully-qualified syntax for `narrow::Length` calls ([#364](https://github.com/mbrobbel/narrow/pull/364))

## [0.12.8](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.7...narrow-v0.12.8) - 2025-03-17

### Other

- *(deps)* bump uuid from 1.15.1 to 1.16.0 ([#362](https://github.com/mbrobbel/narrow/pull/362))
- *(deps)* bump once_cell from 1.21.0 to 1.21.1 ([#361](https://github.com/mbrobbel/narrow/pull/361))

## [0.12.7](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.6...narrow-v0.12.7) - 2025-03-13

### Other

- *(deps)* bump quote from 1.0.39 to 1.0.40 ([#359](https://github.com/mbrobbel/narrow/pull/359))

## [0.12.6](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.5...narrow-v0.12.6) - 2025-03-11

### Other

- *(deps)* bump once_cell from 1.20.3 to 1.21.0 ([#357](https://github.com/mbrobbel/narrow/pull/357))

## [0.12.5](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.4...narrow-v0.12.5) - 2025-03-10

### Other

- *(deps)* bump syn from 2.0.99 to 2.0.100 ([#356](https://github.com/mbrobbel/narrow/pull/356))
- *(deps)* bump rustversion from 1.0.19 to 1.0.20 ([#355](https://github.com/mbrobbel/narrow/pull/355))
- *(deps)* bump proc-macro-crate from 3.2.0 to 3.3.0 ([#354](https://github.com/mbrobbel/narrow/pull/354))
- *(deps)* bump bytes from 1.10.0 to 1.10.1 ([#353](https://github.com/mbrobbel/narrow/pull/353))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.98 to 0.5.99 ([#351](https://github.com/mbrobbel/narrow/pull/351))

## [0.12.4](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.3...narrow-v0.12.4) - 2025-03-04

### Added

- impl `Extend<T>` for `DenseUnionArray<T, ...>` ([#347](https://github.com/mbrobbel/narrow/pull/347))

### Other

- *(deps)* bump syn from 2.0.98 to 2.0.99 ([#350](https://github.com/mbrobbel/narrow/pull/350))
- *(deps)* bump proc-macro2 from 1.0.93 to 1.0.94 ([#349](https://github.com/mbrobbel/narrow/pull/349))
- *(deps)* bump quote from 1.0.38 to 1.0.39 ([#348](https://github.com/mbrobbel/narrow/pull/348))
- *(deps)* bump actions/download-artifact from 4.1.8 to 4.1.9 ([#342](https://github.com/mbrobbel/narrow/pull/342))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.94 to 0.5.98 ([#346](https://github.com/mbrobbel/narrow/pull/346))
- *(deps)* bump macrotest from 1.0.13 to 1.1.0 ([#339](https://github.com/mbrobbel/narrow/pull/339))
- *(deps)* bump the arrow group across 1 directory with 2 updates ([#345](https://github.com/mbrobbel/narrow/pull/345))
- *(deps)* bump chrono from 0.4.39 to 0.4.40 ([#341](https://github.com/mbrobbel/narrow/pull/341))
- *(deps)* bump uuid from 1.14.0 to 1.15.1 ([#344](https://github.com/mbrobbel/narrow/pull/344))
- *(deps)* bump uuid from 1.13.2 to 1.14.0 ([#335](https://github.com/mbrobbel/narrow/pull/335))

## [0.12.3](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.2...narrow-v0.12.3) - 2025-02-20

### Added

- `ExtensionType` support for logical arrays, implement for `Uuid` (#183)

### Fixed

- clippy 1.85 warning (#334)

### Other

- *(deps)* bump uuid from 1.13.1 to 1.13.2 (#333)
- remove `doc_cfg` feature (#332)

## [0.12.2](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.1...narrow-v0.12.2) - 2025-02-17

### Other

- *(deps)* bump the arrow group with 5 updates (#330)
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.90 to 0.5.94 (#329)
- *(deps)* bump once_cell from 1.20.2 to 1.20.3 (#327)

## [0.12.1](https://github.com/mbrobbel/narrow/compare/narrow-v0.12.0...narrow-v0.12.1) - 2025-02-06

### Added

- re-export arrow crates for `arrow-rs` feature (#309)

### Other

- *(deps)* bump uuid from 1.12.1 to 1.13.1 (#326)
- *(deps)* bump syn from 2.0.96 to 2.0.98 (#322)
- *(deps)* bump the arrow group with 5 updates (#321)
- *(deps)* bump bytes from 1.9.0 to 1.10.0 (#325)
- reduce the number of benchmarks (#324)
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.89 to 0.5.90 (#320)
- add custom `cfg` for expand test (#323)
- switch to `arm64` hosted runners (#319)
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.88 to 0.5.89 (#318)
- *(deps)* bump rand from 0.8.5 to 0.9.0 (#317)
- *(deps)* bump uuid from 1.12.0 to 1.12.1 (#316)
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.86 to 0.5.88 (#315)
- *(deps)* bump uuid from 1.11.1 to 1.12.0 (#314)
- *(deps)* bump proc-macro2 from 1.0.92 to 1.0.93 (#313)
- *(deps)* bump uuid from 1.11.0 to 1.11.1 (#312)
- *(deps)* bump syn from 2.0.95 to 2.0.96 (#311)

## [0.12.0](https://github.com/mbrobbel/narrow/compare/narrow-v0.11.5...narrow-v0.12.0) - 2025-01-08

### Added

- [**breaking**] change nullability abstraction to use non-const generic (#294)

### Fixed

- restore `ArrayType<Self>` supertrait for `FixedSize` trait (#297)

### Other

- *(ci)* dependabot ignore `dtolnay/install` (#308)
- *(deps)* bump syn from 2.0.94 to 2.0.95 (#307)
- *(deps)* bump syn from 2.0.93 to 2.0.94 (#306)
- *(deps)* bump syn from 2.0.92 to 2.0.93 (#305)
- *(deps)* bump rustversion from 1.0.18 to 1.0.19 (#304)
- *(deps)* bump syn from 2.0.91 to 2.0.92 (#303)
- *(deps)* bump quote from 1.0.37 to 1.0.38 (#302)
- *(deps)* bump the arrow group with 5 updates (#300)
- *(deps)* bump syn from 2.0.90 to 2.0.91 (#301)
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.85 to 0.5.86 (#298)
- *(deps)* bump chrono from 0.4.38 to 0.4.39 (#299)
- some small README improvements (#296)

## [0.11.5](https://github.com/mbrobbel/narrow/compare/narrow-v0.11.4...narrow-v0.11.5) - 2024-12-02

### Other

- update Cargo.lock dependencies
- *(deps)* bump syn from 2.0.89 to 2.0.90 ([#291](https://github.com/mbrobbel/narrow/pull/291))

## [0.11.4](https://github.com/mbrobbel/narrow/compare/narrow-v0.11.3...narrow-v0.11.4) - 2024-11-28

### Other

- *(deps)* bump bytes from 1.8.0 to 1.9.0 ([#288](https://github.com/mbrobbel/narrow/pull/288))
- move more bounds to the associated type position ([#289](https://github.com/mbrobbel/narrow/pull/289))
- fix some 1.83 clippy lints ([#287](https://github.com/mbrobbel/narrow/pull/287))
- *(deps)* bump proc-macro2 from 1.0.91 to 1.0.92 ([#283](https://github.com/mbrobbel/narrow/pull/283))
- *(deps)* bump syn from 2.0.87 to 2.0.89 ([#284](https://github.com/mbrobbel/narrow/pull/284))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.84 to 0.5.85 ([#285](https://github.com/mbrobbel/narrow/pull/285))

## [0.11.3](https://github.com/mbrobbel/narrow/compare/narrow-v0.11.2...narrow-v0.11.3) - 2024-11-21

### Other

- *(deps)* bump the arrow group with 5 updates ([#281](https://github.com/mbrobbel/narrow/pull/281))
- *(deps)* bump proc-macro2 from 1.0.89 to 1.0.91 ([#282](https://github.com/mbrobbel/narrow/pull/282))
- *(deps)* bump codecov/codecov-action from 4 to 5 ([#280](https://github.com/mbrobbel/narrow/pull/280))
- *(deps)* bump MarcoIeni/release-plz-action from 0.5.83 to 0.5.84 ([#279](https://github.com/mbrobbel/narrow/pull/279))
- *(release)* update release-plz config ([#276](https://github.com/mbrobbel/narrow/pull/276))

## [0.11.2](https://github.com/mbrobbel/narrow/compare/narrow-v0.11.1...narrow-v0.11.2) - 2024-11-11

### Other

- *(ci)* use GitHub app token in release workflow ([#275](https://github.com/mbrobbel/narrow/pull/275))
- use `release-plz` ([#273](https://github.com/mbrobbel/narrow/pull/273))
- *(ci)* merge some rust jobs ([#272](https://github.com/mbrobbel/narrow/pull/272))


## v0.11.1 (2024-11-04)

### Refactor

 - <csr-id-b2ae31cb8cbd018c518e32882342f300834ede4c/> Simplified type signatures related to `ArrayType::Array`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 22 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#269](https://github.com/mbrobbel/narrow/issues/269)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#269](https://github.com/mbrobbel/narrow/issues/269)**
    - Simplified type signatures related to `ArrayType::Array` ([`b2ae31c`](https://github.com/mbrobbel/narrow/commit/b2ae31cb8cbd018c518e32882342f300834ede4c))
</details>

## v0.11.0 (2024-10-10)

<csr-id-3f7bf132b07be6d15898e0a240fd8985ff3d1ff9/>

### Chore (BREAKING)

 - <csr-id-3f7bf132b07be6d15898e0a240fd8985ff3d1ff9/> bump the arrow group with 5 updates

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 8 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#239](https://github.com/mbrobbel/narrow/issues/239)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#239](https://github.com/mbrobbel/narrow/issues/239)**
    - Bump the arrow group with 5 updates ([`3f7bf13`](https://github.com/mbrobbel/narrow/commit/3f7bf132b07be6d15898e0a240fd8985ff3d1ff9))
</details>

## v0.10.0 (2024-10-01)

### New Features

 - <csr-id-eea8fc443e5ee2e224a99d15fc50d2c40efec41f/> add `data_type` method to `arrow-rs` `Array` extension trait

### New Features (BREAKING)

 - <csr-id-22608e3bdd59da2774c74eed714d752e58c33818/> project struct array fields in `arrow` conversion

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 10 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#253](https://github.com/mbrobbel/narrow/issues/253), [#254](https://github.com/mbrobbel/narrow/issues/254)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#253](https://github.com/mbrobbel/narrow/issues/253)**
    - Add `data_type` method to `arrow-rs` `Array` extension trait ([`eea8fc4`](https://github.com/mbrobbel/narrow/commit/eea8fc443e5ee2e224a99d15fc50d2c40efec41f))
 * **[#254](https://github.com/mbrobbel/narrow/issues/254)**
    - Project struct array fields in `arrow` conversion ([`22608e3`](https://github.com/mbrobbel/narrow/commit/22608e3bdd59da2774c74eed714d752e58c33818))
</details>

## v0.9.2 (2024-09-20)

### New Features

 - <csr-id-bc0a6114eba19f7b2d0ff23858521cf01b879362/> support `arrow` conversion of `LogicalArray` to `GenericListArray`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 8 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#251](https://github.com/mbrobbel/narrow/issues/251)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#251](https://github.com/mbrobbel/narrow/issues/251)**
    - Support `arrow` conversion of `LogicalArray` to `GenericListArray` ([`bc0a611`](https://github.com/mbrobbel/narrow/commit/bc0a6114eba19f7b2d0ff23858521cf01b879362))
</details>

## v0.9.1 (2024-09-12)

### New Features

 - <csr-id-156828632e951157a45551a591849fc0c0663a40/> impl `LogicalArrayType` for `VariableSizeBinary` to fix `IntoIterator` when used in `StructArray`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#248](https://github.com/mbrobbel/narrow/issues/248)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#248](https://github.com/mbrobbel/narrow/issues/248)**
    - Impl `LogicalArrayType` for `VariableSizeBinary` to fix `IntoIterator` when used in `StructArray` ([`1568286`](https://github.com/mbrobbel/narrow/commit/156828632e951157a45551a591849fc0c0663a40))
</details>

## v0.9.0 (2024-09-12)

### New Features (BREAKING)

 - <csr-id-3e728419ff5050cf454c6b6b78d4bf0ca9bc8e45/> add `IntoIterator` for `VariableSizeBinaryArray`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 5 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#247](https://github.com/mbrobbel/narrow/issues/247)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#247](https://github.com/mbrobbel/narrow/issues/247)**
    - Add `IntoIterator` for `VariableSizeBinaryArray` ([`3e72841`](https://github.com/mbrobbel/narrow/commit/3e728419ff5050cf454c6b6b78d4bf0ca9bc8e45))
</details>

## v0.8.7 (2024-09-06)

### New Features

 - <csr-id-465a8ce6697cd2cf9591025f14c9d250b12fcc22/> Add function to `StructArray` that returns the Arrow schema

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 day passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#245](https://github.com/mbrobbel/narrow/issues/245)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#245](https://github.com/mbrobbel/narrow/issues/245)**
    - Add function to `StructArray` that returns the Arrow schema ([`465a8ce`](https://github.com/mbrobbel/narrow/commit/465a8ce6697cd2cf9591025f14c9d250b12fcc22))
</details>

## v0.8.6 (2024-09-05)

### New Features

 - <csr-id-f64067366594960c5161f0057b684b883e481564/> impl `Clone` for `Nullable`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#243](https://github.com/mbrobbel/narrow/issues/243)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#243](https://github.com/mbrobbel/narrow/issues/243)**
    - Impl `Clone` for `Nullable` ([`f640673`](https://github.com/mbrobbel/narrow/commit/f64067366594960c5161f0057b684b883e481564))
</details>

## v0.8.5 (2024-09-05)

### New Features

 - <csr-id-e77196c759e488b8a7ab92d5864e43e13ce243f3/> impl `Clone` for arrays
 - <csr-id-53859628d31bee9ebdacd4c05e70cf548cd2cd69/> add `ArrayType` impl for `Box<T>`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 1 day passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#238](https://github.com/mbrobbel/narrow/issues/238), [#242](https://github.com/mbrobbel/narrow/issues/242)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#238](https://github.com/mbrobbel/narrow/issues/238)**
    - Add `ArrayType` impl for `Box<T>` ([`5385962`](https://github.com/mbrobbel/narrow/commit/53859628d31bee9ebdacd4c05e70cf548cd2cd69))
 * **[#242](https://github.com/mbrobbel/narrow/issues/242)**
    - Impl `Clone` for arrays ([`e77196c`](https://github.com/mbrobbel/narrow/commit/e77196c759e488b8a7ab92d5864e43e13ce243f3))
</details>

## v0.8.4 (2024-09-03)

### New Features

 - <csr-id-69b83cdac7fc3a48e2b10c60b3b4bf2d627c52b0/> add `dyn arrow_array::Array` conversions for union arrays

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#232](https://github.com/mbrobbel/narrow/issues/232)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#232](https://github.com/mbrobbel/narrow/issues/232)**
    - Add `dyn arrow_array::Array` conversions for union arrays ([`69b83cd`](https://github.com/mbrobbel/narrow/commit/69b83cdac7fc3a48e2b10c60b3b4bf2d627c52b0))
</details>

## v0.8.3 (2024-09-02)

### New Features

 - <csr-id-5972c2bf51660bea0ab916ca18ecb7e1bf92275a/> add `NaiveDate` and `TimeDelta` from `chrono`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 17 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#230](https://github.com/mbrobbel/narrow/issues/230)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#230](https://github.com/mbrobbel/narrow/issues/230)**
    - Add `NaiveDate` and `TimeDelta` from `chrono` ([`5972c2b`](https://github.com/mbrobbel/narrow/commit/5972c2bf51660bea0ab916ca18ecb7e1bf92275a))
</details>

## v0.8.2 (2024-08-16)

### New Features

 - <csr-id-2f937bb44fa76861f0781e340af0eee1b4306f3f/> add `map` feature with logical array support for `HashMap`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#223](https://github.com/mbrobbel/narrow/issues/223)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#223](https://github.com/mbrobbel/narrow/issues/223)**
    - Add `map` feature with logical array support for `HashMap` ([`2f937bb`](https://github.com/mbrobbel/narrow/commit/2f937bb44fa76861f0781e340af0eee1b4306f3f))
</details>

## v0.8.1 (2024-08-15)

### New Features

 - <csr-id-d4435a4980b59d4262fa6aec6d710351010f7a9d/> add `chrono` feature

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 9 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#167](https://github.com/mbrobbel/narrow/issues/167)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#167](https://github.com/mbrobbel/narrow/issues/167)**
    - Add `chrono` feature ([`d4435a4`](https://github.com/mbrobbel/narrow/commit/d4435a4980b59d4262fa6aec6d710351010f7a9d))
</details>

## v0.8.0 (2024-08-06)

### New Features (BREAKING)

 - <csr-id-d0c62de6886f8672990f6cb0fd2722ce2d049bd0/> convert to nullable arrays from `arrow-rs` arrays without null buffers

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 41 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#218](https://github.com/mbrobbel/narrow/issues/218)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#218](https://github.com/mbrobbel/narrow/issues/218)**
    - Convert to nullable arrays from `arrow-rs` arrays without null buffers ([`d0c62de`](https://github.com/mbrobbel/narrow/commit/d0c62de6886f8672990f6cb0fd2722ce2d049bd0))
</details>

## v0.7.7 (2024-06-26)

### New Features

 - <csr-id-15cc68c2ee0433cae7c8f1e7837549e4ccb81e97/> add more missing `ArrayType` implementations

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#193](https://github.com/mbrobbel/narrow/issues/193)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#193](https://github.com/mbrobbel/narrow/issues/193)**
    - Add more missing `ArrayType` implementations ([`15cc68c`](https://github.com/mbrobbel/narrow/commit/15cc68c2ee0433cae7c8f1e7837549e4ccb81e97))
</details>

## v0.7.6 (2024-06-26)

### Bug Fixes

 - <csr-id-6c677a2648d04f98dda6b2fa31c7c64869aec121/> add `ArrayType` for `Vec<Option<T>>` and fix `Option<Vec<Option<T>>>` impl

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#192](https://github.com/mbrobbel/narrow/issues/192)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#192](https://github.com/mbrobbel/narrow/issues/192)**
    - Add `ArrayType` for `Vec<Option<T>>` and fix `Option<Vec<Option<T>>>` impl ([`6c677a2`](https://github.com/mbrobbel/narrow/commit/6c677a2648d04f98dda6b2fa31c7c64869aec121))
</details>

## v0.7.5 (2024-06-25)

### New Features

 - <csr-id-40cb3a52d61cb7ebfea7899124e19aa246df9f26/> Add support for variable size binary interop with arrow-rs

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#191](https://github.com/mbrobbel/narrow/issues/191)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#191](https://github.com/mbrobbel/narrow/issues/191)**
    - Add support for variable size binary interop with arrow-rs ([`40cb3a5`](https://github.com/mbrobbel/narrow/commit/40cb3a52d61cb7ebfea7899124e19aa246df9f26))
</details>

## v0.7.4 (2024-06-25)

### Bug Fixes

 - <csr-id-7d30c00b374a6d5ccc392b864ef8a3d49f022734/> return `Large` variants of datatypes in `arrow::Array::as_field`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 11 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#190](https://github.com/mbrobbel/narrow/issues/190)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#190](https://github.com/mbrobbel/narrow/issues/190)**
    - Return `Large` variants of datatypes in `arrow::Array::as_field` ([`7d30c00`](https://github.com/mbrobbel/narrow/commit/7d30c00b374a6d5ccc392b864ef8a3d49f022734))
</details>

## v0.7.3 (2024-06-14)

### Bug Fixes

 - <csr-id-7ef38de406691158cd9cded10ba628240a116dc1/> 1.79 warning

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 3 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#188](https://github.com/mbrobbel/narrow/issues/188)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#188](https://github.com/mbrobbel/narrow/issues/188)**
    - 1.79 warning ([`7ef38de`](https://github.com/mbrobbel/narrow/commit/7ef38de406691158cd9cded10ba628240a116dc1))
</details>

## v0.7.2 (2024-06-10)

### New Features

 - <csr-id-6385862260520f9f00bee1ea8e76d0c80df4d64e/> Implement `IntoIterator` for `VariableSizeListArray`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 2 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#186](https://github.com/mbrobbel/narrow/issues/186)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#186](https://github.com/mbrobbel/narrow/issues/186)**
    - Implement `IntoIterator` for `VariableSizeListArray` ([`6385862`](https://github.com/mbrobbel/narrow/commit/6385862260520f9f00bee1ea8e76d0c80df4d64e))
</details>

## v0.7.1 (2024-06-07)

### New Features

 - <csr-id-0093b2235bf25ed76cfd27ff7be821588e9aed15/> implement `IntoIterator` for `UnionArray`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#184](https://github.com/mbrobbel/narrow/issues/184)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#184](https://github.com/mbrobbel/narrow/issues/184)**
    - Implement `IntoIterator` for `UnionArray` ([`0093b22`](https://github.com/mbrobbel/narrow/commit/0093b2235bf25ed76cfd27ff7be821588e9aed15))
</details>

## v0.7.0 (2024-06-06)

<csr-id-f3f3a9f692ff6f633765a643c7c07eb57c6fb524/>

### Documentation

 - <csr-id-c4a6e6cf8a64f96633d0422197651257b0143cae/> docs.rs defines `--cfg=docsrs` by default

### New Features

 - <csr-id-a074bfe6901aea1fc6817b076cfc874e5beb2a90/> implement `IntoIterator` for `FixedSizeListArray`

### Refactor

 - <csr-id-f3f3a9f692ff6f633765a643c7c07eb57c6fb524/> clean up `arrow-rs` interop `FixedSizeBinaryArray` impls and tests

### New Features (BREAKING)

 - <csr-id-8128b7dad369b59c439de7a4a43ef4ee8d518c34/> fix `union` array `arrow-rs` conversion

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release.
 - 49 days passed between releases.
 - 4 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 4 unique issues were worked on: [#166](https://github.com/mbrobbel/narrow/issues/166), [#176](https://github.com/mbrobbel/narrow/issues/176), [#178](https://github.com/mbrobbel/narrow/issues/178), [#179](https://github.com/mbrobbel/narrow/issues/179)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#166](https://github.com/mbrobbel/narrow/issues/166)**
    - Fix `union` array `arrow-rs` conversion ([`8128b7d`](https://github.com/mbrobbel/narrow/commit/8128b7dad369b59c439de7a4a43ef4ee8d518c34))
 * **[#176](https://github.com/mbrobbel/narrow/issues/176)**
    - Implement `IntoIterator` for `FixedSizeListArray` ([`a074bfe`](https://github.com/mbrobbel/narrow/commit/a074bfe6901aea1fc6817b076cfc874e5beb2a90))
 * **[#178](https://github.com/mbrobbel/narrow/issues/178)**
    - Docs.rs defines `--cfg=docsrs` by default ([`c4a6e6c`](https://github.com/mbrobbel/narrow/commit/c4a6e6cf8a64f96633d0422197651257b0143cae))
 * **[#179](https://github.com/mbrobbel/narrow/issues/179)**
    - Clean up `arrow-rs` interop `FixedSizeBinaryArray` impls and tests ([`f3f3a9f`](https://github.com/mbrobbel/narrow/commit/f3f3a9f692ff6f633765a643c7c07eb57c6fb524))
</details>

## v0.6.0 (2024-04-18)

<csr-id-89ea9fccaccd7592e6e52cc72c022032ae0ff020/>

### Chore

 - <csr-id-89ea9fccaccd7592e6e52cc72c022032ae0ff020/> remove unused `IndexMut` trait

### New Features (BREAKING)

 - <csr-id-96496750aad8d20904fab222ff6fbb445a246bdb/> add `FixedSizeBinaryArray` and use it for `Uuid`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 72 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#155](https://github.com/mbrobbel/narrow/issues/155), [#171](https://github.com/mbrobbel/narrow/issues/171)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#155](https://github.com/mbrobbel/narrow/issues/155)**
    - Remove unused `IndexMut` trait ([`89ea9fc`](https://github.com/mbrobbel/narrow/commit/89ea9fccaccd7592e6e52cc72c022032ae0ff020))
 * **[#171](https://github.com/mbrobbel/narrow/issues/171)**
    - Add `FixedSizeBinaryArray` and use it for `Uuid` ([`9649675`](https://github.com/mbrobbel/narrow/commit/96496750aad8d20904fab222ff6fbb445a246bdb))
</details>

## v0.5.0 (2024-02-06)

### New Features (BREAKING)

 - <csr-id-a2276a006e5b08348cbc57b5870968b90738caa8/> add parquet write support for `UnionArray`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#149](https://github.com/mbrobbel/narrow/issues/149)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#149](https://github.com/mbrobbel/narrow/issues/149)**
    - Add parquet write support for `UnionArray` ([`a2276a0`](https://github.com/mbrobbel/narrow/commit/a2276a006e5b08348cbc57b5870968b90738caa8))
</details>

## v0.4.4 (2024-02-06)

### New Features

 - <csr-id-02c54a7dc49da3e1adcabdad63b22fca2e8fa2c9/> add `arrow` `NullArray` interop

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#147](https://github.com/mbrobbel/narrow/issues/147)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#147](https://github.com/mbrobbel/narrow/issues/147)**
    - Add `arrow` `NullArray` interop ([`02c54a7`](https://github.com/mbrobbel/narrow/commit/02c54a7dc49da3e1adcabdad63b22fca2e8fa2c9))
</details>

## v0.4.3 (2024-02-05)

### New Features

 - <csr-id-645514bed37dc9329a1673a60cff353664a90ef3/> add `UnionArray`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 5 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#146](https://github.com/mbrobbel/narrow/issues/146)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#146](https://github.com/mbrobbel/narrow/issues/146)**
    - Add `UnionArray` ([`645514b`](https://github.com/mbrobbel/narrow/commit/645514bed37dc9329a1673a60cff353664a90ef3))
</details>

## v0.4.2 (2024-01-31)

### Documentation

 - <csr-id-d0276bcb145826120d731ec9fcac2771025a499d/> update `UuidArray`'s documentation

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 day passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#144](https://github.com/mbrobbel/narrow/issues/144)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#144](https://github.com/mbrobbel/narrow/issues/144)**
    - Update `UuidArray`'s documentation ([`d0276bc`](https://github.com/mbrobbel/narrow/commit/d0276bcb145826120d731ec9fcac2771025a499d))
</details>

## v0.4.1 (2024-01-29)

### New Features

 - <csr-id-e576ed3a4964a50a850610b881d455319b76fe76/> `LogicalArray` to support logical types

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 7 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#124](https://github.com/mbrobbel/narrow/issues/124)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#124](https://github.com/mbrobbel/narrow/issues/124)**
    - `LogicalArray` to support logical types ([`e576ed3`](https://github.com/mbrobbel/narrow/commit/e576ed3a4964a50a850610b881d455319b76fe76))
</details>

## v0.4.0 (2024-01-22)

<csr-id-117a4f383870446e39ad5cb3593e56f6dda09ca1/>
<csr-id-11c8970d7e3335914f7eb511e3b115ff2edd0de2/>

### Chore

 - <csr-id-117a4f383870446e39ad5cb3593e56f6dda09ca1/> fix clippy 1.75.0 warnings
   Fixes new 1.75.0 clippy warnings.
 - <csr-id-11c8970d7e3335914f7eb511e3b115ff2edd0de2/> enable more lints

### New Features

 - <csr-id-fcb49b34bcadbdd6e1e51534ae1b94a6b896c8c6/> convert `StructArray` from `arrow_array::StructArray`
   This enables roundtripping through a parquet file.
 - <csr-id-b4c49b09601a23df564157f9df6de12ac692142b/> convert `StructArray` from `arrow_array::StructArray`
 - <csr-id-b5210c7a558d4c665a93f609d26d5882f17a3970/> add `arrow-rs` interop support for `FixedSizeListArray`
   Adds support for interop between `narrow::array::FixedSizeListArray` and
   `arrow_array::FixedSizeListArray`.
 - <csr-id-b4d403802f3321875762486f2fb90d34b424fe56/> add `arrow-rs` interop support for `FixedSizeListArray`
 - <csr-id-e84f00ce5c12c27bee0d53cf46c94b86af55f184/> add `FixedSizeListArray`
 - <csr-id-bfc13993867f3e2bb496cd28e850c2cca64746e2/> add non-nullable to nullable conversion

### Bug Fixes

 - <csr-id-fabc404518bc639c0d84ca499b112b70fc4362b5/> bound on `ArrayType` implementation for arrays
   The `FixedSize` bound was used when arrays were stored in
   `FixedSizePrimitiveArray`.
 - <csr-id-54eda3c6d9938a28103efb379324292cda5f389f/> clippy warning
 - <csr-id-59cdb4af4b72656d21c9bfeac9d61c1c3dfe0e0d/> remove comment
 - <csr-id-b6b922c7b9948fcab9491d0ca739879863f6473c/> remove `FixedSize` impl for tuple
 - <csr-id-10aacdf0ee143770f9f0c09134e6b7e865358fd8/> offset extend impl for nullable data
   For nullable data it should also flatten the option iterator.
 - <csr-id-60fb809c72704657cd5bf850f3f43c2f468beb7a/> offset extend impl for nullable data

### New Features (BREAKING)

 - <csr-id-374aedf4a7e5b875516f11fb03544d3470d4ae19/> add `arrow-rs` features for buffer and array interop
   Adds interop with `arrow-rs`. The added `parquet` example demonstrates
   what this enables.
 - <csr-id-36b2343fb7b95d38e71147031b700c97e273df18/> add `FixedSizeListArray`
 - <csr-id-3b60bbe4dadd67917e07ee22f2cadc91be47e0fa/> add `OffsetElement` and `UnionType` to the `Array` GAT of `ArrayType`
   This adds generics for offset element type (`i32` or `i64`) and union
   layout (sparse or dense) to the `Array` type constructor of the
   `ArrayType` trait.
   
   This is not ideal without default types for the generics in a generic
   associated type, but the alternatives are worse (making `ArrayType`
   generic over these types with defaults).
 - <csr-id-a3613c534c43ff51e4a163a20d90e6d24168d6a3/> add `OffsetElement` and `UnionType` to the `Array` GAT of `ArrayType`
 - <csr-id-7db53c26d3b6a9666f1dc1a91ee298384c273a02/> add item associated type to `Unit` trait
   To support using `NullArray` for unit variants of enums in
   `UnionArrays`, this adds an `Item` associated type to the `Unit` trait,
   which converts into the type implementing `Unit`, allowing code
   generation of types for unit enum variants which implement `Unit` and
   convert to instances of the variants of the original enum.
 - <csr-id-3a7f327f6d2ecce592a3f0abeb6d2ce9fdb57aed/> add item associated type to `Unit` trait

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 52 commits contributed to the release.
 - 173 days passed between releases.
 - 20 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 11 unique issues were worked on: [#100](https://github.com/mbrobbel/narrow/issues/100), [#102](https://github.com/mbrobbel/narrow/issues/102), [#107](https://github.com/mbrobbel/narrow/issues/107), [#108](https://github.com/mbrobbel/narrow/issues/108), [#109](https://github.com/mbrobbel/narrow/issues/109), [#110](https://github.com/mbrobbel/narrow/issues/110), [#117](https://github.com/mbrobbel/narrow/issues/117), [#118](https://github.com/mbrobbel/narrow/issues/118), [#123](https://github.com/mbrobbel/narrow/issues/123), [#136](https://github.com/mbrobbel/narrow/issues/136), [#98](https://github.com/mbrobbel/narrow/issues/98)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#100](https://github.com/mbrobbel/narrow/issues/100)**
    - Add `arrow-rs` features for buffer and array interop ([`374aedf`](https://github.com/mbrobbel/narrow/commit/374aedf4a7e5b875516f11fb03544d3470d4ae19))
 * **[#102](https://github.com/mbrobbel/narrow/issues/102)**
    - Add non-nullable to nullable conversion ([`bfc1399`](https://github.com/mbrobbel/narrow/commit/bfc13993867f3e2bb496cd28e850c2cca64746e2))
 * **[#107](https://github.com/mbrobbel/narrow/issues/107)**
    - Add `Index` trait ([`fa91089`](https://github.com/mbrobbel/narrow/commit/fa91089d342713d6bf9b678811184cdc8a9962a1))
 * **[#108](https://github.com/mbrobbel/narrow/issues/108)**
    - Add item associated type to `Unit` trait ([`7db53c2`](https://github.com/mbrobbel/narrow/commit/7db53c26d3b6a9666f1dc1a91ee298384c273a02))
 * **[#109](https://github.com/mbrobbel/narrow/issues/109)**
    - Add `OffsetElement` and `UnionType` to the `Array` GAT of `ArrayType` ([`3b60bbe`](https://github.com/mbrobbel/narrow/commit/3b60bbe4dadd67917e07ee22f2cadc91be47e0fa))
 * **[#110](https://github.com/mbrobbel/narrow/issues/110)**
    - Add `FixedSizeListArray` ([`36b2343`](https://github.com/mbrobbel/narrow/commit/36b2343fb7b95d38e71147031b700c97e273df18))
 * **[#117](https://github.com/mbrobbel/narrow/issues/117)**
    - Add `arrow-rs` interop support for `FixedSizeListArray` ([`b5210c7`](https://github.com/mbrobbel/narrow/commit/b5210c7a558d4c665a93f609d26d5882f17a3970))
 * **[#118](https://github.com/mbrobbel/narrow/issues/118)**
    - Convert `StructArray` from `arrow_array::StructArray` ([`fcb49b3`](https://github.com/mbrobbel/narrow/commit/fcb49b34bcadbdd6e1e51534ae1b94a6b896c8c6))
 * **[#123](https://github.com/mbrobbel/narrow/issues/123)**
    - Bound on `ArrayType` implementation for arrays ([`fabc404`](https://github.com/mbrobbel/narrow/commit/fabc404518bc639c0d84ca499b112b70fc4362b5))
 * **[#136](https://github.com/mbrobbel/narrow/issues/136)**
    - Fix clippy 1.75.0 warnings ([`117a4f3`](https://github.com/mbrobbel/narrow/commit/117a4f383870446e39ad5cb3593e56f6dda09ca1))
 * **[#98](https://github.com/mbrobbel/narrow/issues/98)**
    - Offset extend impl for nullable data ([`10aacdf`](https://github.com/mbrobbel/narrow/commit/10aacdf0ee143770f9f0c09134e6b7e865358fd8))
 * **Uncategorized**
    - Convert `StructArray` from `arrow_array::StructArray` ([`b4c49b0`](https://github.com/mbrobbel/narrow/commit/b4c49b09601a23df564157f9df6de12ac692142b))
    - Add missing tests ([`6c703bd`](https://github.com/mbrobbel/narrow/commit/6c703bd829f73ebffdb0bba17e22c9b6d145d112))
    - Clippy warning ([`54eda3c`](https://github.com/mbrobbel/narrow/commit/54eda3c6d9938a28103efb379324292cda5f389f))
    - Add `arrow-rs` interop support for `FixedSizeListArray` ([`b4d4038`](https://github.com/mbrobbel/narrow/commit/b4d403802f3321875762486f2fb90d34b424fe56))
    - Add direct `RecordBatch` conversion for `StructArray` ([`8f0c5b2`](https://github.com/mbrobbel/narrow/commit/8f0c5b23ddc769dddb7e3c7b762a06d4528603fa))
    - Remove a comment ([`d9c076f`](https://github.com/mbrobbel/narrow/commit/d9c076f727fd2ba3554002cf12d1785654b4f2a8))
    - Add parquet example ([`094f3a0`](https://github.com/mbrobbel/narrow/commit/094f3a0cc51916d3c8d7bcec11b778a6ed46769c))
    - Generalize more string array methods ([`bc0f459`](https://github.com/mbrobbel/narrow/commit/bc0f4595a6177ff8a7869bbc77d53cec3a839a12))
    - Generalize stringarray extend impl ([`66b4970`](https://github.com/mbrobbel/narrow/commit/66b497031f655497b203b06bb8fcf30439a8f71a))
    - Split out implementations and add more tests ([`ea99db7`](https://github.com/mbrobbel/narrow/commit/ea99db71a558f3397a5aa169f95860bfae92d0dd))
    - Fix some clippy warnings ([`25c7367`](https://github.com/mbrobbel/narrow/commit/25c7367b5eb2ada1a2ae5b3fad4c695e9956fa3e))
    - Change interaction with `ArrowNativeType` ([`6c43438`](https://github.com/mbrobbel/narrow/commit/6c4343880fc55c9191fee30c96a3ecf5c513622e))
    - Merge branch 'main' into arrow-array ([`8ee0a2c`](https://github.com/mbrobbel/narrow/commit/8ee0a2cdf0ccac0299dae175c79a3730e440a55f))
    - Add nested test ([`63c6e8d`](https://github.com/mbrobbel/narrow/commit/63c6e8df8df779940fab20a1c418e275732ba5d2))
    - Add `IntoIterator` implementation, change `ArrayType` for `[T: FixedSize; N]` ([`b631643`](https://github.com/mbrobbel/narrow/commit/b6316436287a64547e32942eef117fbba8283b14))
    - Add `FixedSizeListArray` ([`e84f00c`](https://github.com/mbrobbel/narrow/commit/e84f00ce5c12c27bee0d53cf46c94b86af55f184))
    - Add `OffsetElement` and `UnionType` to the `Array` GAT of `ArrayType` ([`a3613c5`](https://github.com/mbrobbel/narrow/commit/a3613c534c43ff51e4a163a20d90e6d24168d6a3))
    - Add item associated type to `Unit` trait ([`3a7f327`](https://github.com/mbrobbel/narrow/commit/3a7f327f6d2ecce592a3f0abeb6d2ce9fdb57aed))
    - Fix docs ([`d440189`](https://github.com/mbrobbel/narrow/commit/d440189b39aae772c8e85c691fd3c5fd84897529))
    - Use `ArrayBuffer<1>` for `SingleBuffer` ([`34db73e`](https://github.com/mbrobbel/narrow/commit/34db73e1bdf43ae3d65f53278edbdb2386586704))
    - Add indexing to `Offset` ([`a84ee37`](https://github.com/mbrobbel/narrow/commit/a84ee37861584d9e4d8d54d29c1826180f597c26))
    - Add `Index` trait ([`97747b5`](https://github.com/mbrobbel/narrow/commit/97747b5d2620d1ce14e26b0c2b3e01dcd8d27b91))
    - Remove comment ([`59cdb4a`](https://github.com/mbrobbel/narrow/commit/59cdb4af4b72656d21c9bfeac9d61c1c3dfe0e0d))
    - Enable more lints ([`11c8970`](https://github.com/mbrobbel/narrow/commit/11c8970d7e3335914f7eb511e3b115ff2edd0de2))
    - Merge branch 'main' into arrow-array ([`8ddf760`](https://github.com/mbrobbel/narrow/commit/8ddf7602a212a597ab2b59f37873cb8dc8c7d214))
    - Add non-nullable to nullable conversion ([`11f75e0`](https://github.com/mbrobbel/narrow/commit/11f75e05af187c7f17bf63b44c7ae03e4c78cf3d))
    - Add `BooleanArray` conversion ([`21547b1`](https://github.com/mbrobbel/narrow/commit/21547b16b5823c67c81471c9cdc4cfda0137963d))
    - Rename feature to `arrow-rs` ([`afbb962`](https://github.com/mbrobbel/narrow/commit/afbb9624ba0307c60f0e8ec828e2efe5c37967ea))
    - Move `arrow-rs` interop to `arrow` module ([`e39ad3b`](https://github.com/mbrobbel/narrow/commit/e39ad3b169c620524a31a8d652203065e2bddfad))
    - Fix warning ([`c5c09f0`](https://github.com/mbrobbel/narrow/commit/c5c09f0b311f054a3f604664ac3539db70f40351))
    - Merge branch 'main' into arrow-array ([`42ba214`](https://github.com/mbrobbel/narrow/commit/42ba2140040bde130feb58278fc0b0a9ca6465f8))
    - Remove `FixedSize` impl for tuple ([`b6b922c`](https://github.com/mbrobbel/narrow/commit/b6b922c7b9948fcab9491d0ca739879863f6473c))
    - Implicit conversion to `ArrowBuffer` from `VecBuffer` is now supported ([`9494ce2`](https://github.com/mbrobbel/narrow/commit/9494ce2f8bf9058e9981f1c1bda0561f93e4f317))
    - Merge branch 'main' into arrow-array ([`bdb17bc`](https://github.com/mbrobbel/narrow/commit/bdb17bc66b570dc0bada75273604425e046b156c))
    - Add `BufferType` implementation for `arrow_buffer::ScalarBuffer` ([`44e3567`](https://github.com/mbrobbel/narrow/commit/44e35671a0935ad82c10b93960c8667af09d5dc8))
    - Make conversion generic over buffer type ([`e2b40f1`](https://github.com/mbrobbel/narrow/commit/e2b40f1c10c41132a764d3a67342d0afa9abf44f))
    - Add `arrow-array` feature for zero-copy array interop ([`26e746c`](https://github.com/mbrobbel/narrow/commit/26e746cb40da0a90cb8311a3e4108256f57859b9))
    - Use `BufferBuilder` abstraction ([`7b5dab9`](https://github.com/mbrobbel/narrow/commit/7b5dab923acb8ed8656bc6567a6a0615bbedcf43))
    - Offset extend impl for nullable data ([`60fb809`](https://github.com/mbrobbel/narrow/commit/60fb809c72704657cd5bf850f3f43c2f468beb7a))
    - Some fixes and tests ([`3cfe877`](https://github.com/mbrobbel/narrow/commit/3cfe877c2db7c29a9ec91f02e34102f12c1e1588))
    - Setup `arrow-buffer` interop ([`4d0d333`](https://github.com/mbrobbel/narrow/commit/4d0d33390521c369f26f9aa2940f13c6266d0ad7))
</details>

## v0.3.4 (2023-08-01)

### Bug Fixes

 - <csr-id-8fb5f2f5b2559a5c77efc7193514befad815cddb/> `ArrayType` derive for named structs
   ```rust
   #[derive(ArrayType, Default)]
   struct Bar<T> {
   a: u32,
   b: Option<bool>,
   c: T,
   }
   
   let input = [
   Some(Bar {
   a: 1,
   b: Some(false),
   c: None,
   }),
   None,
   Some(Bar {
   a: 2,
   b: None,
   c: Some(()),
   }),
   ];
   
   let array = input.into_iter().collect::<StructArray<Bar<_>, true>>();
   assert_eq!(array.len(), 3);
   assert_eq!(array.is_valid(0), Some(true));
   assert_eq!(array.is_null(1), Some(true));
   assert_eq!(array.is_valid(2), Some(true));
   
   let int_array = &array.0.as_ref().a;
   assert_eq!(int_array.0.as_slice(), &[1, Default::default(), 2]);
   
   let bool_array = &array.0.as_ref().b;
   assert_eq!(
   bool_array.into_iter().collect::<Vec<_>>(),
   &[Some(false), None, None]
   );
   
   let null_array = &array.0.as_ref().c;
   assert_eq!(null_array.is_null(0), Some(true));
   assert_eq!(null_array.is_null(1), Some(true));
   assert_eq!(null_array.is_valid(2), Some(true));
   
   let input = [
   Some(Bar {
   a: 1,
   b: None,
   c: false,
   }),
   None,
   ];
   let array = input.into_iter().collect::<StructArray<Bar<_>, true>>();
   assert_eq!(array.len(), 2);
   ```

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 4 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#82](https://github.com/mbrobbel/narrow/issues/82)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#82](https://github.com/mbrobbel/narrow/issues/82)**
    - `ArrayType` derive for named structs ([`8fb5f2f`](https://github.com/mbrobbel/narrow/commit/8fb5f2f5b2559a5c77efc7193514befad815cddb))
 * **Uncategorized**
    - Consolidate the common items for the different field types ([`427bebb`](https://github.com/mbrobbel/narrow/commit/427bebbd80dadead8260440b02ec283e29cc58ef))
    - Add derive support for named structs ([`538c16c`](https://github.com/mbrobbel/narrow/commit/538c16c1e47673b0a924e3fd9b3208e00ead36ec))
</details>

## v0.3.3 (2023-07-27)

### Bug Fixes

 - <csr-id-9a48422f4a8de0f9b5d109ce44c4c9a14544116a/> `ArrayType` derive for tuple structs
   ```rust
   #[derive(ArrayType, Default)]
   struct Foo<'a>(u32, u16, &'a str);
   
   #[derive(ArrayType, Default)]
   struct Bar<'a>(Foo<'a>);
   
   #[derive(ArrayType, Default)]
   struct FooBar<'a, T>(Bar<'a>, T);
   
   let input = [
   FooBar(Bar(Foo(1, 2, "n")), false),
   FooBar(Bar(Foo(1, 2, "arrow")), false),
   ];
   let array = input.into_iter().collect::<StructArray<FooBar<_>>>();
   assert_eq!(array.len(), 2);
   
   let input = vec![
   Some(vec![Some(FooBar(Bar(Foo(42, 0, "!"), 1234))]),
   None,
   Some(vec![None]),
   Some(vec![None, None]),
   ];
   let array = input
   .into_iter()
   .collect::<VariableSizeListArray<StructArray<FooBar<_>, true>, true>>();
   assert_eq!(array.len(), 4);
   ```
 - <csr-id-1db19ad5f65ec2d690e2fbcb1292812bfaba2abb/> `ArrayType` derive for tuple structs

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#80](https://github.com/mbrobbel/narrow/issues/80)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#80](https://github.com/mbrobbel/narrow/issues/80)**
    - `ArrayType` derive for tuple structs ([`9a48422`](https://github.com/mbrobbel/narrow/commit/9a48422f4a8de0f9b5d109ce44c4c9a14544116a))
 * **Uncategorized**
    - `ArrayType` derive for tuple structs ([`1db19ad`](https://github.com/mbrobbel/narrow/commit/1db19ad5f65ec2d690e2fbcb1292812bfaba2abb))
</details>

## v0.3.2 (2023-07-27)

### Bug Fixes

 - <csr-id-a7a3f79a98fc15879aabf677b17e12bb285ce57f/> `ArrayType` derive for unit structs
   Add support to derive `ArrayType` for unit structs:
   ```rust
   #[derive(ArrayType, Copy, Clone, Default)]
   struct Foo;
   
   let array = [Foo; 5].into_iter().collect::<StructArray<Foo>>();
   assert_eq!(array.len(), 5);
   
   let array = [Some(Foo); 5].into_iter().collect::<StructArray<Foo, true>>();
   assert_eq!(array.len(), 5);
   assert!(array.all_valid());
   ```
 - <csr-id-e951ed1510214d09794168f1b385289359b76b1c/> `ArrayType` derive for unit structs

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#79](https://github.com/mbrobbel/narrow/issues/79)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#79](https://github.com/mbrobbel/narrow/issues/79)**
    - `ArrayType` derive for unit structs ([`a7a3f79`](https://github.com/mbrobbel/narrow/commit/a7a3f79a98fc15879aabf677b17e12bb285ce57f))
 * **Uncategorized**
    - Fix test ([`d67a5c9`](https://github.com/mbrobbel/narrow/commit/d67a5c9e6424fcf1865fdc7a13ad0cc6299c4740))
    - `ArrayType` derive for unit structs ([`e951ed1`](https://github.com/mbrobbel/narrow/commit/e951ed1510214d09794168f1b385289359b76b1c))
</details>

## v0.3.1 (2023-07-27)

<csr-id-17bf9944762a9b036fd6d1a5fa5280f2e68dba03/>

### Chore

 - <csr-id-17bf9944762a9b036fd6d1a5fa5280f2e68dba03/> fix gh release

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Fix gh release ([`17bf994`](https://github.com/mbrobbel/narrow/commit/17bf9944762a9b036fd6d1a5fa5280f2e68dba03))
</details>

## v0.3.0 (2023-07-27)

### Documentation

 - <csr-id-10e3027af7051ffcbe3a9d128ac4667881a05b17/> update `Validity` docs
 - <csr-id-12f9079fdf85ab741f02498a1baa820f57e494af/> update `Validity` docs

### Bug Fixes

 - <csr-id-50c9d81cdce63ca6c3500d2c436ce4c3712a506d/> add `BufferRef` and `BufferRefMut` impls for `BooleanArray`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#77](https://github.com/mbrobbel/narrow/issues/77)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#77](https://github.com/mbrobbel/narrow/issues/77)**
    - Update `Validity` docs ([`10e3027`](https://github.com/mbrobbel/narrow/commit/10e3027af7051ffcbe3a9d128ac4667881a05b17))
 * **Uncategorized**
    - Update `Validity` docs ([`12f9079`](https://github.com/mbrobbel/narrow/commit/12f9079fdf85ab741f02498a1baa820f57e494af))
    - Add `BufferRef` and `BufferRefMut` impls for `BooleanArray` ([`50c9d81`](https://github.com/mbrobbel/narrow/commit/50c9d81cdce63ca6c3500d2c436ce4c3712a506d))
</details>

## v0.2.5 (2023-07-27)

<csr-id-adc3f3b5ff5854ece947fe4dbee33e8d8cf5fff6/>
<csr-id-aeefe446e6845ab203e72685d37fc263e1cbd2a5/>

### Bug Fixes

 - <csr-id-ce9a69ec685371790fc4acc4713d1390470a4289/> rename buffer generic of `Nullable` to match other generic buffers
 - <csr-id-1e2265e2d12cd07121dde541f611cb8c350400a3/> add missing `BitmapRef`, `BitmapRefMut` and `ValidityBitmap` implementations
   When arrays are nullable they should provide access to the validity
   bitmap and the methods of the `ValidityBitmap` trait to get nullability
   information.
 - <csr-id-faeca97ab9785b3d9f2c55ac9ab94ba90a9c1c6f/> add missing `BitmapRef`, `BitmapRefMut` and `ValidityBitmap` implementations

### Test

 - <csr-id-adc3f3b5ff5854ece947fe4dbee33e8d8cf5fff6/> `FromIterator` for `VariableSizeListArray` with nullable child array
 - <csr-id-aeefe446e6845ab203e72685d37fc263e1cbd2a5/> `FromIterator` for nested nullable `VariableSizeListArray`

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 5 commits contributed to the release.
 - 5 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#74](https://github.com/mbrobbel/narrow/issues/74)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#74](https://github.com/mbrobbel/narrow/issues/74)**
    - Add missing `BitmapRef`, `BitmapRefMut` and `ValidityBitmap` implementations ([`1e2265e`](https://github.com/mbrobbel/narrow/commit/1e2265e2d12cd07121dde541f611cb8c350400a3))
 * **Uncategorized**
    - Rename buffer generic of `Nullable` to match other generic buffers ([`ce9a69e`](https://github.com/mbrobbel/narrow/commit/ce9a69ec685371790fc4acc4713d1390470a4289))
    - `FromIterator` for `VariableSizeListArray` with nullable child array ([`adc3f3b`](https://github.com/mbrobbel/narrow/commit/adc3f3b5ff5854ece947fe4dbee33e8d8cf5fff6))
    - `FromIterator` for nested nullable `VariableSizeListArray` ([`aeefe44`](https://github.com/mbrobbel/narrow/commit/aeefe446e6845ab203e72685d37fc263e1cbd2a5))
    - Add missing `BitmapRef`, `BitmapRefMut` and `ValidityBitmap` implementations ([`faeca97`](https://github.com/mbrobbel/narrow/commit/faeca97ab9785b3d9f2c55ac9ab94ba90a9c1c6f))
</details>

## v0.2.2 (2023-07-26)

<csr-id-3cbea45adf8eb3095220f8e55f78327eb9798036/>

### Chore

 - <csr-id-3cbea45adf8eb3095220f8e55f78327eb9798036/> remove some comments

### Bug Fixes

 - <csr-id-f244d3afb4e6daad54afe796f0d84f053b2f1b26/> specify derive crate version to fix publish

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 62 commits contributed to the release.
 - 726 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#69](https://github.com/mbrobbel/narrow/issues/69), [#70](https://github.com/mbrobbel/narrow/issues/70)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#69](https://github.com/mbrobbel/narrow/issues/69)**
    - Remove some comments ([`3cbea45`](https://github.com/mbrobbel/narrow/commit/3cbea45adf8eb3095220f8e55f78327eb9798036))
 * **[#70](https://github.com/mbrobbel/narrow/issues/70)**
    - Specify derive crate version to fix publish ([`f244d3a`](https://github.com/mbrobbel/narrow/commit/f244d3afb4e6daad54afe796f0d84f053b2f1b26))
 * **Uncategorized**
    - Specify derive crate version to fix publish ([`e192fd5`](https://github.com/mbrobbel/narrow/commit/e192fd541649954faa7b69b2c2dc1a0939a20133))
    - Remove some comments ([`048f330`](https://github.com/mbrobbel/narrow/commit/048f330edc5df2ddc370cf81d8a59fe0b909ad51))
    - Merge #62 ([`5deccd3`](https://github.com/mbrobbel/narrow/commit/5deccd3dfd6e1e7d05566c8db5fe6aff52ba6072))
    - Fix clippy warning ([`9b7b2e6`](https://github.com/mbrobbel/narrow/commit/9b7b2e6b459bf6fddc03ff2d808476c5d27b0810))
    - Clean up ([`b5a048f`](https://github.com/mbrobbel/narrow/commit/b5a048fd58f097ce3d0a35f2410a1b5da54aec71))
    - Update arrays with different offset implementation. Data no longer gets default values for nulls. ([`c646637`](https://github.com/mbrobbel/narrow/commit/c646637a4aed03aab49323aa80cee6d15a1b9963))
    - A different offset abstraction ([`195c1e9`](https://github.com/mbrobbel/narrow/commit/195c1e92b307dd89075d3db044cf52163ba38738))
    - Add variable size list array ([`299a9c3`](https://github.com/mbrobbel/narrow/commit/299a9c3d01ec7e3db4df62704edc7ec3597dbc2b))
    - Add more array types ([`9d5a01f`](https://github.com/mbrobbel/narrow/commit/9d5a01f55d3d6aa574d4fd715a98fbc0e5c8f5d4))
    - Add `BooleanArray` ([`f121d15`](https://github.com/mbrobbel/narrow/commit/f121d154dd2687faf02c54ca7f4f4a6b9ad7e968))
    - Drop `FixedSize` impl for tuples with more than 1 field ([`1fdf1ab`](https://github.com/mbrobbel/narrow/commit/1fdf1abb96edd24e6e8921651552a5bfecb52d0e))
    - Change ~some~ all things ([`952ccf0`](https://github.com/mbrobbel/narrow/commit/952ccf0cbc69d18a3624dc3699a57905bfeb18be))
    - Merge #60 ([`35b199c`](https://github.com/mbrobbel/narrow/commit/35b199cc35233f93829404ed6cb85aacf987f324))
    - Fix clippy warning ([`d76f69d`](https://github.com/mbrobbel/narrow/commit/d76f69dc9263a77f4919f820ea13afb9c4cfd852))
    - Merge #54 ([`65f518a`](https://github.com/mbrobbel/narrow/commit/65f518aad8060a5a033ab05f7fef9ebb13adffce))
    - Add `ValidityBitmap::validity_bitmap_mut` and improve test ([`aea75f2`](https://github.com/mbrobbel/narrow/commit/aea75f2f2371cd52b9d10d2764a4107484faa66b))
    - Add some flexibility to `Nullable` ([`4949c03`](https://github.com/mbrobbel/narrow/commit/4949c03e95f5de7278f652759b6944439c84593e))
    - Merge #53 ([`411b13d`](https://github.com/mbrobbel/narrow/commit/411b13ddfdfe311e97dd8cf0c3e66f6bef22ab8f))
    - Implement `ArrayType` for `str` ([`6824595`](https://github.com/mbrobbel/narrow/commit/6824595ed7feb2291b8a27cd178f5eb552886ff3))
    - Merge #50 ([`8edbfdc`](https://github.com/mbrobbel/narrow/commit/8edbfdce61be8d1365f5cab2f9b33fb79335a2db))
    - Add RunEndEncoded array ([`804f552`](https://github.com/mbrobbel/narrow/commit/804f55216f23589382d173bbdadb581b32ecd15b))
    - Merge #49 ([`7ba4008`](https://github.com/mbrobbel/narrow/commit/7ba4008fd164be59a58bee16cd8fa3ed9411c4d3))
    - Address review comments ([`f8d4f64`](https://github.com/mbrobbel/narrow/commit/f8d4f645f3b49357e41785df5319f8e40e41f17e))
    - Cargo clippy ([`fe182c7`](https://github.com/mbrobbel/narrow/commit/fe182c7d0f084b54a4c0f38ccb1dce39ae86a9da))
    - Impl ValidityBitmap from StringArray ([`19ae85c`](https://github.com/mbrobbel/narrow/commit/19ae85c5b6b42d4c7a2cbd6abca31c57676e40c3))
    - Merge #47 ([`f4e88e6`](https://github.com/mbrobbel/narrow/commit/f4e88e65cee6e01dcd03485789465d2af2f31244))
    - Fix formatting ([`18cf56a`](https://github.com/mbrobbel/narrow/commit/18cf56af4209a02564e2f53e705cbfd6c9313c4e))
    - Fix more clippy warnings ([`958d948`](https://github.com/mbrobbel/narrow/commit/958d94872074014318715ba1d06f909505e7f344))
    - Fix clippy warnings ([`0d5ebd4`](https://github.com/mbrobbel/narrow/commit/0d5ebd40bb7864b47e9007750affce9aab6be192))
    - Merge #44 ([`747d40c`](https://github.com/mbrobbel/narrow/commit/747d40c985c4de99a99e52dcf3f20350bf2cee72))
    - Add logo to rustdoc ([`cc0735e`](https://github.com/mbrobbel/narrow/commit/cc0735e6d558e3ea7004b15bb3144dc575be1955))
    - Merge #40 ([`69d6758`](https://github.com/mbrobbel/narrow/commit/69d6758f40cf521f0964741a47e9eb725f40c5cf))
    - Add bitmap buffer trait bound ([`a2b1ac1`](https://github.com/mbrobbel/narrow/commit/a2b1ac1d134bb8918a6a34df8d532175c4a31736))
    - Compile using stable Rust ([`74cdd1f`](https://github.com/mbrobbel/narrow/commit/74cdd1f77443a33456e832b2ab47f07edf5945d4))
    - Merge #37 ([`80ae645`](https://github.com/mbrobbel/narrow/commit/80ae6452950512a5860cbb2d154f7d4883573dca))
    - The feature `generic_associated_types` has been stable since 1.66.0-nightly ([`65206cb`](https://github.com/mbrobbel/narrow/commit/65206cb98201110563a2570920b2fb1abefd57b1))
    - Merge #36 ([`e43cb5b`](https://github.com/mbrobbel/narrow/commit/e43cb5b428f7d5c96492aecf5a00ed388f438ae8))
    - Fix clippy warnings ([`280e4b8`](https://github.com/mbrobbel/narrow/commit/280e4b894dd596ddfabd426cfeaf1b5a420e222a))
    - Merge #35 ([`34c4399`](https://github.com/mbrobbel/narrow/commit/34c4399aaeb3edc23ca84eee494c1cd3f3d28131))
    - Add Nullable and Validity ([`9a29600`](https://github.com/mbrobbel/narrow/commit/9a2960045d13051fd31949ac1df2c0a7b88fb74f))
    - Merge #34 ([`9582618`](https://github.com/mbrobbel/narrow/commit/95826183b8ac32dfb41a864b53637388a0399a34))
    - Add offset to Bitmap for zero-copy slicing on non-byte boundaries ([`b663f01`](https://github.com/mbrobbel/narrow/commit/b663f01cd960c78219da2066e2abdd02223d0817))
    - Merge #28 ([`51ac77b`](https://github.com/mbrobbel/narrow/commit/51ac77b24414046aaa095b75090d8216ca520f69))
    - Remove stuff from previous iteration ([`2eab5f1`](https://github.com/mbrobbel/narrow/commit/2eab5f1dbe630faef3af5d587bb54612dc2da1d3))
    - Remove Primitive impl for usize and isize ([`17316be`](https://github.com/mbrobbel/narrow/commit/17316be2e18269bb2faeffd8f7397bfb812b80f2))
    - Fix unresolved doc link to Offset ([`4b81186`](https://github.com/mbrobbel/narrow/commit/4b81186840d3719aede603635345d61b4fc7f5af))
    - Starting afresh ([`aa7f5c2`](https://github.com/mbrobbel/narrow/commit/aa7f5c2881006a8c79c9716f62c0dfeb9387405a))
    - Merge #26 ([`474f797`](https://github.com/mbrobbel/narrow/commit/474f7975231db518f0bdce024353b47ca9410dd5))
    - Fix ArrayType impl for Rust array types ([`c170c3d`](https://github.com/mbrobbel/narrow/commit/c170c3d36f121593c032f5d5bcb431d1de8ea716))
    - Merge #25 ([`15a77e7`](https://github.com/mbrobbel/narrow/commit/15a77e7cf48bac2b05e7ded072eb2f0e34e80c4a))
    - Remove bitvec dependency ([`e97195f`](https://github.com/mbrobbel/narrow/commit/e97195fd7571f221d063e26e8d6f6ff86ebda5a6))
    - Merge #24 ([`6ae74be`](https://github.com/mbrobbel/narrow/commit/6ae74be3c07d67173b25392165b53eb80fa908b9))
    - Fix Bitmap storage to match Arrow specification ([`543e8b2`](https://github.com/mbrobbel/narrow/commit/543e8b2666c6dd073333901986d67e02f0e03825))
    - Merge #21 ([`56ba436`](https://github.com/mbrobbel/narrow/commit/56ba436f08068e851c7a3a5e25ea869b09191e6e))
    - Fix unused_must_use warning ([`08d2918`](https://github.com/mbrobbel/narrow/commit/08d2918dff5cbd36b437edbd55675380fbdb4397))
    - Drop Clone bound for IntoIterator impl for NullArray ([`0b2fb93`](https://github.com/mbrobbel/narrow/commit/0b2fb93f9d96a1b795260b407c398795becc641f))
    - Fix clippy::len-without-is-empty for NullArray ([`7b84230`](https://github.com/mbrobbel/narrow/commit/7b842308af2fcef9f1eca48329579d8c153da613))
    - Modify NullArray to support Array derive for unit structs ([`e69d915`](https://github.com/mbrobbel/narrow/commit/e69d915340208e8b06b34ae6fc0aca6c98319d44))
    - Merge #20 ([`1649196`](https://github.com/mbrobbel/narrow/commit/1649196c7fb92c7302905a6cfeacb0889255a5c4))
    - Migrate to 2021 edition ([`60d723d`](https://github.com/mbrobbel/narrow/commit/60d723d3a721d8578ffe96ea857c7b9d124147ed))
</details>

## v0.1.0 (2021-07-30)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 16 commits contributed to the release.
 - 0 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Merge #11 ([`4c4ead6`](https://github.com/mbrobbel/narrow/commit/4c4ead678350d72b069f8e817a094f0805b8c229))
    - Merge #12 ([`60fe6a9`](https://github.com/mbrobbel/narrow/commit/60fe6a9ff7fea980a3918ef601bbf57f69dfa800))
    - Include dictionary module ([`c87977d`](https://github.com/mbrobbel/narrow/commit/c87977dd9263f0e69f52721b566fb3c2fb3a6195))
    - Add DictionaryArray ([`6824088`](https://github.com/mbrobbel/narrow/commit/6824088b8c4ded9ee049aa587791d45c74c93981))
    - Add some comments ([`eccdee3`](https://github.com/mbrobbel/narrow/commit/eccdee3fd76a657e97f62f55831d9d6cb0c05510))
    - Add NullArray and UnionArray ([`ccd93d3`](https://github.com/mbrobbel/narrow/commit/ccd93d3d45163ba25cb1ddfaa9170e6c6233d22c))
    - Fix Clippy warning ([`6fa88e9`](https://github.com/mbrobbel/narrow/commit/6fa88e90b8b51b449307477675dc8e724ac117e1))
    - Add string array wrapper ([`baecd70`](https://github.com/mbrobbel/narrow/commit/baecd7089927381f62e1cd58043a570b515b377e))
    - Implement iterators for variable size array types ([`4f6e177`](https://github.com/mbrobbel/narrow/commit/4f6e177edef7187a0999fe88e40564474febaae3))
    - Add more Array types ([`02b9400`](https://github.com/mbrobbel/narrow/commit/02b9400edad3990099c99b72c1c0d73217e4bf9b))
    - Vec makes no guarantees about its memory layout ([`a95d324`](https://github.com/mbrobbel/narrow/commit/a95d3241b33b2fb34cbf1fa6ee63b12ba852ea40))
    - Add VariableSizeBinaryArray ([`916b520`](https://github.com/mbrobbel/narrow/commit/916b520584da266a0fee209224b5a12e9f21e2fe))
    - Add FixedSizeArray and BooleanArray ([`39e38f9`](https://github.com/mbrobbel/narrow/commit/39e38f941da1a27cecf543472a8846b05303b2ea))
    - Add Offset ([`b02eb45`](https://github.com/mbrobbel/narrow/commit/b02eb45ccec659d15dd0eca69771ca666f7943cc))
    - Add Buffer, Bitmap, Nullable and Validity ([`7d9df27`](https://github.com/mbrobbel/narrow/commit/7d9df27d1a309d75fbd79db46b1f2445b02d71a1))
    - Setup packages ([`355b72c`](https://github.com/mbrobbel/narrow/commit/355b72cdfcc9e48593efef252564b99066c9ebf9))
</details>

