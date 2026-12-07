# GetEventsOverview200ResponsePlatformsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**profile_id** | Option<**String**> | The profile the forwarding rule belongs to. | [optional]
**account_id** | Option<**String**> |  | [optional]
**platform** | Option<**String**> | Ad platform, such as `metaads` or `googleads`. | [optional]
**account_name** | Option<**String**> |  | [optional]
**destination_name** | Option<**String**> | The destination (pixel, dataset or conversion action) id. | [optional]
**destination_id** | Option<**String**> | The destination (pixel, dataset or conversion action) id, the same as the forwarding rule's destinationId. | [optional]
**sent_today** | Option<**i32**> | Events the platform accepted today. | [optional]
**failed_today** | Option<**i32**> | Events that failed for good today. | [optional]
**dropped_today** | Option<[**models::GetEventsOverview200ResponsePlatformsInnerDroppedToday**](GetEventsOverview200ResponsePlatformsInnerDroppedToday.md)> |  | [optional]
**last_sent_at** | Option<**String**> | Last accepted send in the last 30 days. | [optional]
**last_event_name** | Option<**String**> | Name of the event in that send. | [optional]
**last_error** | Option<**String**> | The platform's error on the last failed send in the last 30 days. | [optional]
**fix_url** | Option<**String**> | Where to fix today's refusals (a Zernio dashboard page or the platform's settings), the most frequent refusal with a known fix first; `null` when none has one. | [optional]
**warnings** | Option<[**Vec<models::GetEventsOverview200ResponsePlatformsInnerWarningsInner>**](GetEventsOverview200ResponsePlatformsInnerWarningsInner.md)> | Why today's events did not reach this destination, with where to fix it: the warnings the dashboard shows. One entry for missing consent, and one per refusal reason today with its own count.  - `consent_missing`: a visitor in the EEA, UK or Switzerland (or a country that could not be told) gave no consent. - `ad_account_not_selected`: the target ad account is no longer selected on the connection. - `invalid`: Zernio refused the event before sending, such as an event time the platform would not take. - `refused`: the platform refused it, and `message` says why. Meta's setup refusals come in English with the fix.  Other drops (consent denied, an expired Google click) are counted in `droppedToday` only. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


