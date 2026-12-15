# Intensity

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**apex** | Option<**f64**> | Peak height: the highest apex intensity over the runs the feature was detected in, or the precursor peak  height for data without an LC-MS trace. In raw instrument counts. | [optional]
**auc** | Option<**f64**> | Area under the chromatographic peak: the highest over the runs the feature was detected in. In raw  instrument counts. Null for data without an LC-MS trace. | [optional]
**apex_percent** | Option<**f64**> | Peak height in percent of the highest peak height its run has held, the best over its runs:  <code>intensity.apexPercent:[10 TO *]</code> keeps the features that reach 10 % of that in at least one run.  A feature without a run is compared with the highest peak height the project has held. | [optional]
**auc_percent** | Option<**f64**> | Area under the peak in percent of the highest area its run has held, the best over its runs.  Null for data without an LC-MS trace. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


