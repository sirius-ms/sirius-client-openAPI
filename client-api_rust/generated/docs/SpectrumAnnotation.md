# SpectrumAnnotation

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**molecular_formula** | Option<**String**> | Molecular formula that has been annotated to this spectrum | [optional]
**adduct** | Option<**String**> | Adduct that has been annotated to this spectrum | [optional]
**exact_mass** | Option<**f64**> | Exact mass based on the annotated molecular formula and ionization | [optional]
**mass_deviation_mz** | Option<**f64**> | Absolute mass deviation of the exact mass to the precursor mass (precursorMz) of this spectrum in mDa | [optional]
**mass_deviation_ppm** | Option<**f64**> | Relative mass deviation of the exact mass to the precursor mass (precursorMz) of this spectrum in ppm | [optional]
**structure_annotation_smiles** | Option<**String**> | EXPERIMENTAL: This field is experimental and may be changed (or even removed) without notice until it is declared stable.  <p>  Smiles of the structure candidate used to derive substructure peak annotations via epimetheus insilico fragmentation  Substructure highlighting (bond and atom indices) refer to this specific SMILES.  If you standardize or canonicalize this SMILES in any way the indices of substructure highlighting might  not match correctly anymore.  <p>  Null if substructure annotation not available or not requested. | [optional]
**structure_annotation_name** | Option<**String**> | EXPERIMENTAL: This field is experimental and may be changed (or even removed) without notice until it is declared stable.  <p>  Name of the structure candidate used to derive substructure peak annotations via epimetheus insilico fragmentation.  <p>  Null if substructure annotation not available or not requested. | [optional]
**structure_annotation_svg** | Option<**String**> | EXPERIMENTAL: This field is experimental and may be changed (or even removed) without notice until it is declared stable.  <p>  SVG graphics of the structure candidate used to derive substructure peak annotations via epimetheus insilico fragmentation  Substructure highlighting (bond and atom indices) refers to this SVG.  <p>  Null if substructure annotation not available or not requested. | [optional]
**structure_annotation_score** | Option<**f64**> | EXPERIMENTAL: This field is experimental and may be changed (or even removed) without notice until it is declared stable.  <p>  Overall score of all substructure annotations computed for this structure candidate (structureAnnotationSmiles)  <p>  Null if substructure annotation not available or not requested. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


