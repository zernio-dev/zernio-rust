# DeleteAccount200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | Option<**String**> |  | [optional]
**purged** | Option<**bool**> | Present with purge=true. True if this request deleted the connection. Retained records and files can remain. | [optional]
**grace_period_ends_at** | Option<**String**> | When the grace period ends. Cleanup can delete the connection after this time unless you reconnect. Absent with purge=true. | [optional]
**warning** | Option<[**models::DeleteAccount200ResponseWarning**](DeleteAccount200ResponseWarning.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


