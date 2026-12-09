# AnyWebsite

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**profile_id** | **String** |  | 
**url** | **String** | The website, such as `https://brand.com`. A bare domain also allows its `www.` host. | 
**ad_accounts** | Option<[**Vec<models::TrackingSiteAdAccountsInner>**](TrackingSiteAdAccountsInner.md)> | The ad accounts the new site sends its conversions to, named as `POST /v1/tracking-sites/ad-accounts/link` names them (from the ad accounts list). Each one is linked to this site only; each ad account and destination may appear once. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


