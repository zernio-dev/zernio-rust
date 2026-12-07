# GoogleCallAssetScheduleWindow

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**day_of_week** | **DayOfWeek** |  (enum: MONDAY, TUESDAY, WEDNESDAY, THURSDAY, FRIDAY, SATURDAY, SUNDAY) | 
**start_hour** | **i32** |  | 
**start_minute** | Option<**StartMinute**> |  (enum: 0, 15, 30, 45) | [optional][default to Variant0]
**end_hour** | **i32** | 24 means midnight at the end of the day, and then endMinute must be 0. | 
**end_minute** | Option<**EndMinute**> |  (enum: 0, 15, 30, 45) | [optional][default to Variant0]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


