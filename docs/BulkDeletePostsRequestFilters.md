# BulkDeletePostsRequestFilters

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | Option<**String**> | A post status, such as `draft`, `scheduled` or `failed`, or a comma-separated list of them. | [optional]
**platform** | Option<**String**> |  | [optional]
**profile_id** | Option<**String**> | A profile id, or a comma-separated list of them. | [optional]
**created_by** | Option<**String**> | The user ID that created the posts. | [optional]
**date_from** | Option<**String**> | Scheduled on or after this date (`YYYY-MM-DD` or ISO 8601). | [optional]
**date_to** | Option<**String**> | Scheduled on or before this date (`YYYY-MM-DD` or ISO 8601). | [optional]
**timezone** | Option<**String**> | IANA timezone for `dateFrom` and `dateTo`. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


