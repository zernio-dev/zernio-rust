# PostCreateResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | Option<**String**> |  | [optional]
**post** | Option<[**models::Post**](Post.md)> |  | [optional]
**warnings** | Option<**Vec<String>**> | Advisory notices about a post that was still created: truncated media, a recycling caveat, a field outside platforms[].platformSpecificData, or another platform's name for an option (e.g. `madeWithAi` on Instagram, which reads `isAiGenerated`). Absent when there are none. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


