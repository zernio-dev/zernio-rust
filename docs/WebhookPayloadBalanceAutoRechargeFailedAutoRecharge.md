# WebhookPayloadBalanceAutoRechargeFailedAutoRecharge

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**attempt** | **i32** | Zero-based attempt counter for this auto top-up charge. | 
**failure_kind** | **FailureKind** | Category of card failure: declined, no_card, or card_verification. (enum: declined, no_card, card_verification) | 
**decline_code** | Option<**String**> | Stripe decline code when available (null for missing card or fraud blocks). | 
**reason** | **String** | Human-readable summary of why the charge failed. | 
**retry_count** | **i32** | Consecutive failed card attempts in this streak. | 
**next_retry_at** | Option<**String**> | UTC time of the next scheduled backoff retry, or null when auto top-up was turned off. | 
**disabled** | **bool** | True when this failure turned auto top-up off (`payment_failed`), false while backoff retries remain. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


