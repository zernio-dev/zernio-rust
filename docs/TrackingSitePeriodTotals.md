# TrackingSitePeriodTotals

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**visits** | Option<**i32**> | Page views without bots or hits held as suspicious. | [optional]
**bots** | Option<**i32**> | Page views from bots. | [optional]
**held** | Option<**i32**> | Hits of any event held as suspicious (an automated browser, or a form bot that filled a hidden field), bots aside: stored, never sent to ad platforms and never counted in `visits`, `purchases`, `leads` or `checkouts`. | [optional]
**consented** | Option<**i32**> | Page views with ad storage consent, at most `visits`. | [optional]
**purchases** | Option<**i32**> | Purchases recorded on the site without hits held as suspicious. | [optional]
**recovered** | Option<**i32**> | Purchases with ad consent for which no browser pixel fired, so only the server reported them. | [optional]
**leads** | Option<**i32**> | Leads recorded on the site without bots or hits held as suspicious. | [optional]
**checkouts** | Option<**i32**> | Checkouts started on the site without bots or hits held as suspicious. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


