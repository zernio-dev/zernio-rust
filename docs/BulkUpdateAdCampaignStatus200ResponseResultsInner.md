# BulkUpdateAdCampaignStatus200ResponseResultsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**platform_campaign_id** | Option<**String**> |  | [optional]
**platform** | Option<**String**> |  | [optional]
**updated** | Option<**Updated**> |  (enum: 0, 1) | [optional]
**skipped** | Option<**Skipped**> |  (enum: 0, 1) | [optional]
**platform_campaign_status** | Option<**String**> | The campaign's own switch read back from the platform; null when it could not be read. | [optional]
**error** | Option<**String**> |  | [optional]
**error_code** | Option<**String**> | Stable machine-readable reason for `error`, present on failed rows: `rate_limited` when the platform throttled the change, `not_found`, `reconnect_required`, `platform_api_error`, or `update_failed` when no finer code applies. New values may be added. | [optional]
**retry_after_seconds** | Option<**i32**> | Seconds to wait before resending this row. Present on throttled rows (`errorCode: rate_limited`) and other retryable failures. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


