# CreatorCampaignPayTerms

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**state** | **State** | `open`: any change. `increase_only`: a creator joined, so only changes that pay creators more. `locked`: none. (enum: open, increase_only, locked) | 
**reason** | Option<**Reason**> | `joined` with `increase_only`. `started`, `earned` or `closed` with `locked`. Null while `open`. (enum: closed, started, earned, joined, ) | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


