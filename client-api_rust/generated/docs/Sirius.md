# Sirius

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enabled** | Option<**bool**> | Indicates whether the tool is enabled. | [optional]
**profile** | Option<[**models::InstrumentProfile**](InstrumentProfile.md)> |  | [optional]
**number_of_candidates** | Option<**i32**> | Number of formula candidates to keep as result list (Formula Candidates). | [optional]
**number_of_candidates_per_ionization** | Option<**i32**> | Use this parameter if you want to force SIRIUS to report at least  NumberOfCandidatesPerIonization results per ionization.  if <= 0, this parameter will have no effect and just the top  NumberOfCandidates results will be reported. | [optional]
**mass_accuracy_ms2ppm** | Option<**f64**> | Maximum allowed mass deviation. Only molecular formulas within this mass window are considered. | [optional]
**isotope_ms2_settings** | Option<[**models::IsotopeMs2Strategy**](IsotopeMs2Strategy.md)> |  | [optional]
**filter_by_isotope_pattern** | Option<**bool**> | When filtering is enabled, molecular formulas are excluded if their theoretical isotope pattern does not match the measured one, even if their MS/MS pattern has high score. | [optional]
**enforce_el_gordo_formula** | Option<**bool**> | El Gordo may predict that an MS/MS spectrum is a lipid spectrum. If enabled, the corresponding molecular formula will be enforced as a molecular formula candidate. | [optional]
**perform_bottom_up_search** | Option<**bool**> | If true, molecular formula generation via bottom up search is enabled. | [optional]
**perform_denovo_below_mz** | Option<**f64**> | Specifies the m/z below which de novo molecular formula generation is enabled. Set to 0 to disable de novo molecular formula generation. | [optional]
**formula_search_dbs** | Option<**Vec<String>**> | List of structure databases to extract molecular formulas from, to reduce the formula search space.  SIRIUS is quite good at de novo formula annotation, so only enable if you have a good reason. | [optional]
**apply_formula_constraints_to_db_and_bottom_up_search** | Option<**bool**> | By default, the formula (element) constraints are only applied to de novo molecular formula generation.  If true, the constraints are as well applied to database search and bottom up search. | [optional]
**enforced_formula_constraints** | Option<**String**> | These configurations hold the information how to autodetect elements based on the given formula constraints.  Note: If the compound is already assigned to a specific molecular formula, this annotation is ignored.  <p>  Enforced: Enforced elements are always considered | [optional]
**fallback_formula_constraints** | Option<**String**> | These configurations hold the information how to autodetect elements based on the given formula constraints.  Note: If the compound is already assigned to a specific molecular formula, this annotation is ignored.  <p>  Fallback: Fallback elements are used, if the auto-detection fails (e.g. no isotope pattern available) | [optional]
**detectable_elements** | Option<**Vec<String>**> | These configurations hold the information how to autodetect elements based on the given formula constraints.  Note: If the compound is already assigned to a specific molecular formula, this annotation is ignored.  <p>  Detectable: Detectable elements are added to the chemical alphabet, if there are indications for them (e.g. in isotope pattern) | [optional]
**ilp_timeout** | Option<[**models::Timeout**](Timeout.md)> |  | [optional]
**use_heuristic** | Option<[**models::UseHeuristic**](UseHeuristic.md)> |  | [optional]
**inject_spec_lib_match_formulas** | Option<**bool**> | If true formula candidates that belong to spectral library matches above a certain threshold will  be injected and preserved for further analyses, no matter which score they have or which filter is applied | [optional]
**min_score_to_inject_spec_lib_match** | Option<**f64**> | Similarity Threshold to inject formula candidates no matter which score/rank they have or which filter settings are applied.  If the threshold is >= 0, formula candidates with a reference spectrum similarity above the threshold will be injected. | [optional]
**min_peaks_to_inject_spec_lib_match** | Option<**i32**> | Matching peaks threshold to inject formula candidates no matter which score they have or which filter is applied. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


