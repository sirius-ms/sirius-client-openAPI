# PeakAnnotation

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**fragment_id** | **i32** | Identifier of the peak/fragment. Can be used to map fragments and peaks  among fragmentation trees and spectra. | 
**molecular_formula** | Option<**String**> | Molecular formula that has been annotated to this peak | [optional]
**adduct** | Option<**String**> | Adduct that has been annotated to this peak | [optional]
**exact_mass** | Option<**f64**> | Exact mass of the annotated molecular formula and adduct | [optional]
**mass_deviation_mz** | Option<**f64**> | Absolute mass deviation of the exact mass to the measured peak mass in mDa | [optional]
**mass_deviation_ppm** | Option<**f64**> | Relative mass deviation of the exact mass to the measured peak mass in ppm | [optional]
**recalibrated_mass_deviation_mz** | Option<**f64**> | Absolute mass deviation of the exact mass to the recalibrated peak mass in mDa | [optional]
**recalibrated_mass_deviation_ppm** | Option<**f64**> | Relative mass deviation of the exact mass to the recalibrated peak mass in ppm | [optional]
**parent_peak** | Option<[**models::ParentPeak**](ParentPeak.md)> |  | [optional]
**substructure_atoms** | Option<**Vec<i32>**> | EXPERIMENTAL: This field is experimental and may be changed (or even removed) without notice until it is declared stable.   Array/List of indices of the atoms of the structure candidate that are part of this fragments substructure  (highlighted atoms) | [optional]
**substructure_bonds** | Option<**Vec<i32>**> | EXPERIMENTAL: This field is experimental and may be changed (or even removed) without notice until it is declared stable.   Array/List of indices of the bonds of the structure candidate that are part of this fragments substructure  (highlighted bonds)   Null if substructure annotation not available or not requested. | [optional]
**substructure_bonds_cut** | Option<**Vec<i32>**> | EXPERIMENTAL: This field is experimental and may be changed (or even removed) without notice until it is declared stable.   Array/List of indices of the bonds of the structure candidate that need to be cut to produce this fragments  substructure (highlighted cut bonds).   Null if substructure annotation not available or not requested. | [optional]
**substructure_score** | Option<**f32**> | EXPERIMENTAL: This field is experimental and may be changed (or even removed) without notice until it is declared stable.   This score roughly reflects the probability of this fragment forming.   This is the score of the path from root to this node which has the maximal score or \"profit\".  The score of a path is equal to the sum of scores of its contained fragments and edges.  Note: Refers to 'totalScore' in CombinatorialNode   Null if substructure annotation not available or not requested. | [optional]
**hydrogen_rearrangements** | Option<**i32**> | EXPERIMENTAL: This field is experimental and may be changed (or even removed) without notice until it is declared stable.   Number of hydrogens rearrangements needed to match the substructure to the fragment formula.   Null if substructure annotation not available or not requested. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


