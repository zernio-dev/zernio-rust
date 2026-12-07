# CreateManagedAdsEnrollment201ResponseBillingSwitch

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | Option<**Status**> |  (enum: active, scheduled, pending, needs_card) | [optional]
**mode** | Option<**String**> |  | [optional]
**migrates_at** | Option<**String**> |  | [optional]
**switch_url** | Option<**String**> |  | [optional]
**pricing** | Option<**std::collections::HashMap<String, serde_json::Value>**> | The plan paid today compared with usage-based billing. Null when it cannot be read. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


