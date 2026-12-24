# GetGoogleBusinessLocationDetails200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**success** | **bool** |  | 
**account_id** | **String** |  | 
**location_id** | **String** |  | 
**location** | [**models::GetGoogleBusinessLocationDetails200ResponseLocation**](GetGoogleBusinessLocationDetails200ResponseLocation.md) |  | 
**title** | Option<**String**> | Business name | [optional]
**regular_hours** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseRegularHours**](GetGoogleBusinessLocationDetails200ResponseRegularHours.md)> |  | [optional]
**special_hours** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseSpecialHours**](GetGoogleBusinessLocationDetails200ResponseSpecialHours.md)> |  | [optional]
**profile** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseProfile**](GetGoogleBusinessLocationDetails200ResponseProfile.md)> |  | [optional]
**website_uri** | Option<**String**> |  | [optional]
**phone_numbers** | Option<[**models::GetGoogleBusinessLocationDetails200ResponsePhoneNumbers**](GetGoogleBusinessLocationDetails200ResponsePhoneNumbers.md)> |  | [optional]
**categories** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseCategories**](GetGoogleBusinessLocationDetails200ResponseCategories.md)> |  | [optional]
**service_items** | Option<[**Vec<models::GetGoogleBusinessLocationDetails200ResponseServiceItemsInner>**](GetGoogleBusinessLocationDetails200ResponseServiceItemsInner.md)> | Services offered (returned when readMask includes 'serviceItems') | [optional]
**name** | Option<**String**> | Google resource name, `locations/{locationId}` | [optional]
**latlng** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseLatlng**](GetGoogleBusinessLocationDetails200ResponseLatlng.md)> |  | [optional]
**storefront_address** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseStorefrontAddress**](GetGoogleBusinessLocationDetails200ResponseStorefrontAddress.md)> |  | [optional]
**service_area** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseServiceArea**](GetGoogleBusinessLocationDetails200ResponseServiceArea.md)> |  | [optional]
**open_info** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseOpenInfo**](GetGoogleBusinessLocationDetails200ResponseOpenInfo.md)> |  | [optional]
**metadata** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseMetadata**](GetGoogleBusinessLocationDetails200ResponseMetadata.md)> |  | [optional]
**more_hours** | Option<[**Vec<models::GetGoogleBusinessLocationDetails200ResponseMoreHoursInner>**](GetGoogleBusinessLocationDetails200ResponseMoreHoursInner.md)> | Extra hours for a department or a type of customer | [optional]
**store_code** | Option<**String**> | Your own identifier for the location (returned when readMask includes 'storeCode') | [optional]
**language_code** | Option<**String**> | Language of the location (returned when readMask includes 'languageCode') | [optional]
**labels** | Option<**Vec<String>**> | Your private tags (returned when readMask includes 'labels') | [optional]
**relationship_data** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseRelationshipData**](GetGoogleBusinessLocationDetails200ResponseRelationshipData.md)> |  | [optional]
**ad_words_location_extensions** | Option<[**models::GetGoogleBusinessLocationDetails200ResponseAdWordsLocationExtensions**](GetGoogleBusinessLocationDetails200ResponseAdWordsLocationExtensions.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


