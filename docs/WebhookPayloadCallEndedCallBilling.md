# WebhookPayloadCallEndedCallBilling

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**meta_cost_usd** | Option<**f64**> | Meta per-minute charge. Billed by Meta DIRECTLY to your WhatsApp Business Account payment method (your separate Meta invoice). Zernio does NOT charge this. Display only. | [optional]
**telnyx_cost_usd** | Option<**f64**> | Component amount. Read billableCostUSD for the Zernio charge. | [optional]
**recording_cost_usd** | Option<**f64**> | Component amount. Read billableCostUSD for the Zernio charge. | [optional]
**billable_cost_usd** | Option<**f64**> | The amount Zernio charges you. Meta bills its fees separately. | [optional]
**total_cost_usd** | Option<**f64**> | Combined total of the Zernio charge and any fees billed directly by Meta. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


