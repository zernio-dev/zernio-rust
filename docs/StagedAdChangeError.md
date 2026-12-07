# StagedAdChangeError

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**code** | Option<**String**> | An error code, or `target_changed` when the object changed on the ad network after staging. | [optional]
**message** | Option<**String**> |  | [optional]
**details** | Option<**std::collections::HashMap<String, serde_json::Value>**> | Only on a failed change. What the write reported: the objects a failed create had already made, the fields an update had written (`appliedFields`), or the result of each item of a list write that failed in part. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


