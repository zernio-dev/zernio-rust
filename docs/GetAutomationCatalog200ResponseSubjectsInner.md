# GetAutomationCatalog200ResponseSubjectsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**each** | Option<**Each**> |  (enum: campaign, adset, ad, keyword, search_term) | [optional]
**platforms** | Option<**Vec<String>**> |  | [optional]
**compare_to** | Option<**Vec<String>**> | The only baselines a condition on this subject may compare with, when it is restricted (keyword and search-term rules compare with their campaign). | [optional]
**metrics** | Option<[**Vec<models::GetAutomationCatalog200ResponseSubjectsInnerMetricsInner>**](GetAutomationCatalog200ResponseSubjectsInnerMetricsInner.md)> |  | [optional]
**steps** | Option<[**Vec<models::GetAutomationCatalog200ResponseSubjectsInnerStepsInner>**](GetAutomationCatalog200ResponseSubjectsInnerStepsInner.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


