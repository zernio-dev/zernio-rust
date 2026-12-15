# AppleAdsPlatformData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**app_id** | Option<**String**> | The App Store id of the app: the digits after `id` in its App Store URL. Required for a new campaign. | [optional]
**default_bid** | **f64** | The ad group's max cost per tap (CPT), in the ad account currency. | 
**search_match** | Option<**bool**> | Lets Apple match the ad group to searches from the app's metadata. Off when omitted. | [optional]
**devices** | Option<**Vec<Devices>**> | The devices the ad group shows on. (enum: IPHONE, IPAD) | [optional]
**customer_type** | Option<**CustomerType**> | Who the new ad group reaches: `all` (the default), `new` (people who never downloaded the campaign's app) or `returning` (people who already did). (enum: all, new, returning) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


