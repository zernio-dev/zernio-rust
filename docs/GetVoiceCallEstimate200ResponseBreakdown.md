# GetVoiceCallEstimate200ResponseBreakdown

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**telnyx_cost_usd** | Option<**f64**> | Connection subtotal for reference. Use billableCostUSD for the quoted charge. | [optional]
**carrier_cost_usd** | Option<**f64**> | Routing component of the connection subtotal, excluding call control. | [optional]
**call_control_cost_usd** | Option<**f64**> | Call control component of the connection subtotal. Zero on SIP trunks. | [optional]
**recording_cost_usd** | Option<**f64**> | Component amount. Read billableCostUSD for the Zernio charge. | [optional]
**transcription_cost_usd** | Option<**f64**> | Component amount. Read billableCostUSD for the Zernio charge. | [optional]
**branded_call_usd** | Option<**f64**> | Branded Calling surcharge, 0 unless `from` is a verified branded number calling a US destination. | [optional]
**billable_cost_usd** | Option<**f64**> | What Zernio bills for the call. | [optional]
**total_cost_usd** | Option<**f64**> | Equals billableCostUSD (no separate Meta bill on PSTN); kept for shape parity with the WhatsApp estimate. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


