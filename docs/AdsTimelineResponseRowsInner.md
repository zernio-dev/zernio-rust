# AdsTimelineResponseRowsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**date** | Option<[**String**](String.md)> |  | [optional]
**currency** | Option<**String**> | ISO 4217 currency of every money field in this row (spend, cpc, cpm, costPerConversion, purchaseValue, actionValues). Null when the currency of the row's ad accounts is unknown. Added 2026-10-23.  An account whose ad accounts bill in different currencies gets one row per currency for that day, never a sum across currencies. | [optional]
**ad_account_id** | Option<**String**> | Only with `breakdown=adAccount`. The platform ad account of this row (e.g. Meta `act_…`); null for rows ingested before 2026-05-13. Added 2026-11-23. | [optional]
**spend** | Option<**f64**> | Native currency units (matches /ads/tree convention), in `currency`. | [optional]
**impressions** | Option<**i32**> |  | [optional]
**reach** | Option<**i32**> | Reach summed across the account's ads for this single day. A person seen by two ads the same day counts twice, and reach is de-duplicated per day only: do NOT sum it across days (people reached on multiple days would be double-counted). | [optional]
**clicks** | Option<**i32**> |  | [optional]
**engagement** | Option<**i32**> |  | [optional]
**ctr** | Option<**f64**> | Click-through rate as a percentage (0 to 100). | [optional]
**cpc** | Option<**f64**> | Cost per click in native currency. | [optional]
**cpm** | Option<**f64**> | Cost per 1000 impressions in native currency. | [optional]
**conversions** | Option<**f64**> | Sum of conversion events over the range. Fractional values are normal (attribution splitting + Google modeled conversions). Meta: the ad set Ads Manager Results (see AdMetrics.conversions). Google: tracked conversions. X / LinkedIn: reported website/lead conversions (added 2026-07). | [optional]
**all_conversions** | Option<**f64**> | All conversions, including actions excluded from the Conversions column (Google metrics.all_conversions; Microsoft Ads AllConversionsQualified, which adds goals with \"Include in Conversions\" off, added 2026-12-05). 0 on platforms without the concept. | [optional]
**conversions_by_type** | Option<**std::collections::HashMap<String, f64>**> | `conversions` split by what was counted. Empty before 2026-11.  - Meta: keys are the action_type (e.g. `offsite_conversion.fb_pixel_purchase`), so a goal change shows as one key ending and another starting. - Google: keys are the conversion action name. - Microsoft Ads (added 2026-12-05): keys are the conversion goal name. - Reddit (added 2026-12): keys are its standard events (`purchase`, `lead`, `sign_up`, `add_to_cart`, `add_to_wishlist`, `page_visit`, `view_content`, `search`, and `custom` for all custom events together), each click-through plus view-through. Reddit `conversions` counts only the ad's key event, so the other events come on top of it. - Other platforms: empty.  | [optional]
**cost_per_conversion** | Option<**f64**> |  | [optional]
**actions** | Option<**std::collections::HashMap<String, f64>**> | Per-action-type counts merged across all ads on this day. Keys are platform-native action types. Reddit: `<event>_clicks` and `<event>_views` for each `conversionsByType` event (added 2026-12). | [optional]
**action_values** | Option<**std::collections::HashMap<String, f64>**> | Monetary mirror of `actions` in native currency. Reddit: keyed by event (`purchase`, `lead`, `sign_up`, `add_to_cart`, `add_to_wishlist`, `custom`), since Reddit reports one value per event. | [optional]
**purchase_value** | Option<**f64**> | Sum of purchase-type action values on this day, native currency. | [optional]
**roas** | Option<**f64**> | Derived purchaseValue / spend. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


