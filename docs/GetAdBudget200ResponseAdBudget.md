# GetAdBudget200ResponseAdBudget

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**state** | **State** | `not_enrolled` before applying, `in_review` while the application is reviewed, `rejected`, then `active`, `low` (the balance runs out soon), `empty` (nothing left) or `paused` (an account is paused for the budget). (enum: not_enrolled, in_review, rejected, active, low, empty, paused) | 
**currency** | **String** |  | 
**balance_cents** | **i32** | The balance available, in cents. Negative while something is owed. | 
**owed_cents** | **i32** | What the balance is below zero (usually ad spend reported late); the next top-up pays it first. 0 when nothing is owed. | 
**owed_explanation** | Option<**String**> | The sentence to show while something is owed. | 
**total_balance_cents** | Option<**i32**> | The whole balance, as Billing shows it: balanceCents plus promo and bonus credit, less usage not posted yet. Absent before billing is set up. | [optional]
**credit_cents** | Option<**i32**> | Promo and bonus credit in totalBalanceCents. Ad spend never uses it; only balanceCents pays ads. 0 when there is none. | [optional]
**internal_billing** | Option<**bool**> | True for a Zernio internal-testing workspace, whose ads are not paid from the balance. | [optional]
**ads_ever_spent** | Option<**bool**> | Whether these ad accounts by Zernio have spent anything yet. False for new accounts with no spend. | [optional]
**negative_breakdown** | Option<[**models::GetAdBudget200ResponseAdBudgetNegativeBreakdown**](GetAdBudget200ResponseAdBudgetNegativeBreakdown.md)> |  | [optional]
**fee_bps** | **i32** | The Zernio fee on media spend, in basis points. Current managed ad spend has no platform fee. | 
**spend_today_cents** | **i32** |  | 
**fee_today_cents** | **i32** |  | 
**spend_month_cents** | **i32** |  | 
**fee_month_cents** | **i32** |  | 
**runway_days** | Option<**i32**> | Whole days of spend the balance covers at the last 7 days' rate. Null without spend. | 
**low_balance** | Option<**LowBalance**> | `low` under 2 days of spend, `critical` under 6 hours. (enum: low, critical, ) | 
**runs_above_cents** | Option<**i32**> | Ads run only while the balance is above this, in cents. At or under it, Zernio pauses ads at the next spend check. It comes from the spend guard and rises with fast spend or a large past balance. Null when the balance does not pay ads. | 
**resumes_above_cents** | Option<**i32**> | Ads Zernio paused for the balance switch back on once it is above this, in cents. On Google accounts it equals `runsAboveCents`; elsewhere it is about twice it. Null when the balance does not pay the ads. | 
**full_speed_above_cents** | Option<**i32**> | Google: above this balance, in cents, your campaigns run at your own daily budgets. Under it, Zernio lowers them on Google so a day at twice the budget plus the fee fits the balance. Null where Zernio does not size budgets. | [optional]
**first_ad_runs_above_cents** | Option<**i32**> | Google, before any campaign has a budget: the balance, in cents, above which a first $1/day ad runs. Null otherwise. | [optional]
**live_daily_budget_cents** | Option<**i32**> | Google: the sum of the daily budgets that can deliver now on your accounts by Zernio, in cents before the fee, as they run on Google. The runway counts at least this plus the fee a day. 0 when none are known (Meta, or not synced yet). | [optional]
**enrollment** | [**models::GetAdBudget200ResponseAdBudgetEnrollment**](GetAdBudget200ResponseAdBudgetEnrollment.md) |  | 
**accounts** | [**Vec<models::GetAdBudget200ResponseAdBudgetAccountsInner>**](GetAdBudget200ResponseAdBudgetAccountsInner.md) |  | 
**pagination** | Option<[**models::GetManagedAdsEnrollment200ResponsePagination**](GetManagedAdsEnrollment200ResponsePagination.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


