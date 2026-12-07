# AutoRecharge

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enabled** | **bool** | Whether auto top-up is on. Charges happen only when this is true and disabledReason is null. | 
**below_cents** | **i32** | The below amount, in cents: when the balance drops below this, auto top-up brings it back to toCents. | 
**to_cents** | **i32** | The back-to amount, in cents. The charge is toCents minus the balance (at least $5, at most toCents unless the balance is below $0 or a monthly fee is due), plus tax. | 
**monthly_limit_cents** | Option<**i32**> | Most auto top-up may add per calendar month (UTC), before tax; null for no limit. | 
**alert_below_cents** | Option<**i32**> | Low-balance email threshold, sent once per drop below it; null for none. | 
**disabled_reason** | Option<**DisabledReason**> | `payment_failed` once a declined charge is not retried, or its one retry fails; updating the card clears it. `charge_error` after 24 charges in a row failed for a reason other than a decline; turning auto top-up back on (`enabled: true`) clears it. (enum: payment_failed, charge_error, ) | 
**disabled_cause** | Option<**DisabledCause**> | With `charge_error`: `billing_address` when the last failure was a billing address that tax cannot be worked out from (fix it, then turn auto top-up back on). Null otherwise. (enum: billing_address, ) | 
**retry_count** | **i32** | Failed charges in a row; 0 once one goes through. | 
**next_retry_at** | Option<**String**> | When a declined auto top-up is tried again; null when none is waiting. | 
**month_recharged_cents** | **i32** | Auto top-ups this calendar month (UTC), paid or being paid, before tax. | 
**awaits_first_payment** | **bool** | True while auto top-up is on but will not charge the saved card until the billing owner adds funds once (paying from the dashboard funding step, which shows the auto top-up line, also counts). Until then a balance at $0 answers 402 `insufficient_balance`. | 
**untouched_default** | **bool** | True while the rule is the default every account starts with, on but never turned on or agreed to by the billing owner (`awaitsFirstPayment` is true too). It charges nothing until a funding step asks, so the dashboard shows auto top-up as off. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


