# GetAdAudience200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**audience** | Option<**serde_json::Value**> |  | [optional]
**platform_data** | Option<**serde_json::Value**> | Fresh data from the platform API.  On a Google Ads user list it also holds `websiteRule` (a website list: `urlContains`, `includesAllVisitors`, `retentionDays`, and `editable`, false when `urlContains` cannot express its conditions), `combinedListRules` (a combined list: `operator` and `userListIds` per rule) and `googleRule` (Google's own rule). Each is null on other list types. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


