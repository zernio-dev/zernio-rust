# ReserveRfPrediction201Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ad_account_id** | Option<**String**> |  | [optional]
**prediction** | Option<[**models::RfPrediction**](RfPrediction.md)> |  | [optional]
**warnings** | Option<**Vec<String>**> | Present only when the reserve succeeded but its details could not be read back from Meta. `prediction` then holds only `predictionId`: the reservation exists, so use it or release it with DELETE. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


