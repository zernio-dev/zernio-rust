# CallRecordBilling

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**meta_minutes** | Option<**f64**> |  | [optional]
**telnyx_seconds** | Option<**f64**> |  | [optional]
**transcription_seconds** | Option<**f64**> |  | [optional]
**transcription_cost_usd** | Option<**f64**> | Component amount. Read billableCostUSD for the Zernio charge. | [optional]
**meta_cost_usd** | Option<**f64**> | WhatsApp channel only. Meta per-minute charge, billed by Meta directly to your WABA. Display only; not billed by Zernio. | [optional]
**telnyx_cost_usd** | Option<**f64**> | Component amount. Read billableCostUSD for the Zernio charge. | [optional]
**recording_cost_usd** | Option<**f64**> | Component amount. Read billableCostUSD for the Zernio charge. | [optional]
**billable_cost_usd** | Option<**f64**> | The amount Zernio charges you. Meta bills its fees separately. | [optional]
**total_cost_usd** | Option<**f64**> | Full cost incl. any Meta portion you pay directly. Display only. | [optional]
**currency** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


