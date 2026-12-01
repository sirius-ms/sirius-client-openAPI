# Zodiac

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enabled** | Option<**bool**> | Indicates whether the tool is enabled. | [optional]
**considered_candidates_at300_mz** | Option<**i32**> | Maximum number of candidate molecular formulas (fragmentation trees computed by SIRIUS) per compound which are considered by ZODIAC for compounds below 300 m/z. | [optional]
**considered_candidates_at800_mz** | Option<**i32**> | Maximum number of candidate molecular formulas (fragmentation trees computed by SIRIUS) per compound which are considered by ZODIAC for compounds above 800 m/z. | [optional]
**run_in_two_steps** | Option<**bool**> | By default, ZODIAC runs a 2-step approach: first running only 'good quality compounds', and afterwards including the remaining ones. | [optional]
**edge_filter_thresholds** | Option<[**models::ZodiacEdgeFilterThresholds**](ZodiacEdgeFilterThresholds.md)> |  | [optional]
**gibbs_sampler_parameters** | Option<[**models::ZodiacEpochs**](ZodiacEpochs.md)> |  | [optional]
**library_search_anchors** | Option<[**models::ZodiacLibraryScoring**](ZodiacLibraryScoring.md)> |  | [optional]
**analogue_search_anchors** | Option<[**models::ZodiacAnalogueNodes**](ZodiacAnalogueNodes.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


