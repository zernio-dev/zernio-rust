# ConnectedStore

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**profile_id** | **String** |  | 
**store_account_id** | **String** | A Shopify, WordPress, Wix, Webflow or Google Tag Manager account connected to the profile. | 
**url** | Option<**String**> | The store's public address, when it differs from the one the store reports. Required with a Google Tag Manager connection. | [optional]
**tag_manager_container** | Option<**String**> | With a Google Tag Manager connection (required there, refused with any other store): the container the tag is published in, as `accounts/{accountId}/containers/{containerId}` (`path` from the containers list). | [optional]
**ad_accounts** | Option<[**Vec<models::TrackingSiteAdAccountsInner>**](TrackingSiteAdAccountsInner.md)> | The ad accounts the new site sends its conversions to, named as `POST /v1/tracking-sites/ad-accounts/link` names them (from the ad accounts list). Each one is linked to this site only; each ad account and destination may appear once. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


