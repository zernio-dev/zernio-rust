# GetManagedAdsCapabilities200ResponseCapabilities

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**unavailable_special_ad_categories** | Option<**Vec<String>**> | Meta special ad categories refused (400) on an ad account by Zernio. | [optional]
**unavailable_special_ad_categories_message** | Option<**String**> |  | [optional]
**unavailable_countries** | Option<[**Vec<models::GetManagedAdsCapabilities200ResponseCapabilitiesUnavailableCountriesInner>**](GetManagedAdsCapabilities200ResponseCapabilitiesUnavailableCountriesInner.md)> |  | [optional]
**unavailable_country_groups** | Option<**Vec<String>**> | Meta country groups that take in an unavailable country. | [optional]
**unavailable_countries_message** | Option<**String**> |  | [optional]
**unavailable_campaign_types** | Option<**Vec<String>**> |  | [optional]
**unavailable_campaign_types_message** | Option<**String**> |  | [optional]
**unavailable_merchant_center** | Option<**bool**> | True: use the Merchant Center Zernio sets up (`POST /v1/connect/googleads/zernio-managed/{managedAdAccountId}/merchant-center`), not your own. | [optional]
**reserved_buying** | Option<[**models::GetManagedAdsCapabilities200ResponseCapabilitiesReservedBuying**](GetManagedAdsCapabilities200ResponseCapabilitiesReservedBuying.md)> |  | [optional]
**checked_changes** | Option<**Vec<String>**> | The kinds of ad changes the Zernio check reviews before they go live. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


