# CreateHostedTopup200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**topup_id** | **String** |  | 
**status** | **Status** |  (enum: processing, paid, credited, requires_action) | 
**page_url** | Option<**String**> | Stripe's page to pay on. Null once the top-up is credited, or while its invoice is still being made. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


