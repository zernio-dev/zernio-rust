# GetBroadcast200ResponseBroadcast

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**name** | Option<**String**> |  | [optional]
**description** | Option<**String**> |  | [optional]
**platform** | Option<**String**> |  | [optional]
**account_id** | Option<**String**> |  | [optional]
**message** | Option<[**models::SendInboxMessageRequestInteractiveFooter**](SendInboxMessageRequestInteractiveFooter.md)> |  | [optional]
**template** | Option<[**models::ListPhoneNumbers200ResponseSandboxTemplate**](ListPhoneNumbers200ResponseSandboxTemplate.md)> |  | [optional]
**segment_filters** | Option<[**models::GetBroadcast200ResponseBroadcastSegmentFilters**](GetBroadcast200ResponseBroadcastSegmentFilters.md)> |  | [optional]
**status** | Option<**Status**> |  (enum: draft, scheduled, sending, completed, failed, cancelled) | [optional]
**scheduled_at** | Option<**String**> |  | [optional]
**started_at** | Option<**String**> |  | [optional]
**completed_at** | Option<**String**> |  | [optional]
**recipient_count** | Option<**i32**> |  | [optional]
**sent_count** | Option<**i32**> | Recipients whose latest status is `sent`: the platform accepted the message and has not confirmed delivery yet. Each recipient counts once, under its latest status, so everyone the broadcast went out to is sentCount + deliveredCount + readCount. | [optional]
**delivered_count** | Option<**i32**> | Recipients whose latest status is `delivered`, not read yet. Everyone it was delivered to is deliveredCount + readCount. | [optional]
**read_count** | Option<**i32**> | Recipients whose latest status is `read`. | [optional]
**failed_count** | Option<**i32**> | Recipients whose send failed. | [optional]
**created_at** | Option<**String**> |  | [optional]
**updated_at** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


