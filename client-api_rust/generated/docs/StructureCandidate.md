# StructureCandidate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**inchi_key** | Option<**String**> | InChIKey of the structure candidate.  Searching with a full 27 character key matches its 2D (skeleton) part, so stereoisomers of the  searched structure are found alike. | [optional]
**smiles** | Option<**String**> |  | [optional]
**structure_name** | Option<**String**> | Name of the structure candidate.  Searching also resolves the searched term as a PubChem synonym, so a structure is found by any  of its common names. | [optional]
**structure_svg** | Option<**String**> | SVG graphics of the structure candidate  OPTIONAL: needs to be added by parameter | [optional]
**db_links** | Option<[**Vec<models::DbLink>**](DBLink.md)> | List of structure database links belonging to the structure candidate  OPTIONAL: needs to be added by parameter | [optional]
**spectral_library_matches** | Option<[**Vec<models::SpectralLibraryMatch>**](SpectralLibraryMatch.md)> | List of spectral library matches belonging to the structure candidate  OPTIONAL: needs to be added by parameter | [optional]
**xlog_p** | Option<**f64**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


