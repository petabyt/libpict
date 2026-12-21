pub const PTP_PACKET_TYPE_COMMAND: u32 = 0x1;
pub const PTP_PACKET_TYPE_DATA: u32 = 0x2;
pub const PTP_PACKET_TYPE_RESPONSE: u32 = 0x3;
pub const PTP_PACKET_TYPE_EVENT: u32 = 0x4;
pub const PTP_OC_GetDeviceInfo: u32 = 0x1001;
pub const PTP_OC_OpenSession: u32 = 0x1002;
pub const PTP_OC_CloseSession: u32 = 0x1003;
pub const PTP_OC_GetStorageIDs: u32 = 0x1004;
pub const PTP_OC_GetStorageInfo: u32 = 0x1005;
pub const PTP_OC_GetNumObjects: u32 = 0x1006;
pub const PTP_OC_GetObjectHandles: u32 = 0x1007;
pub const PTP_OC_GetObjectInfo: u32 = 0x1008;
pub const PTP_OC_GetObject: u32 = 0x1009;
pub const PTP_OC_GetThumb: u32 = 0x100A;
pub const PTP_OC_DeleteObject: u32 = 0x100B;
pub const PTP_OC_SendObjectInfo: u32 = 0x100C;
pub const PTP_OC_SendObject: u32 = 0x100D;
pub const PTP_OC_InitiateCapture: u32 = 0x100E;
pub const PTP_OC_FormatStore: u32 = 0x100F;
pub const PTP_OC_ResetDevice: u32 = 0x1010;
pub const PTP_OC_SelfTest: u32 = 0x1011;
pub const PTP_OC_SetObjectProtection: u32 = 0x1012;
pub const PTP_OC_PowerDown: u32 = 0x1013;
pub const PTP_OC_GetDevicePropDesc: u32 = 0x1014;
pub const PTP_OC_GetDevicePropValue: u32 = 0x1015;
pub const PTP_OC_SetDevicePropValue: u32 = 0x1016;
pub const PTP_OC_ResetDevicePropValue: u32 = 0x1017;
pub const PTP_OC_TerminateOpenCapture: u32 = 0x1018;
pub const PTP_OC_MoveObject: u32 = 0x1019;
pub const PTP_OC_CopyObject: u32 = 0x101A;
pub const PTP_OC_GetPartialObject: u32 = 0x101B;
pub const PTP_OC_InitiateOpenCapture: u32 = 0x101C;
pub const PTP_OC_MTP_GetObjectPropsSupported: u32 = 0x9801;
pub const PTP_OC_MTP_GetObjectPropDesc: u32 = 0x9802;
pub const PTP_OC_MTP_GetObjectPropValue: u32 = 0x9803;
pub const PTP_OC_MTP_SetObjectPropValue: u32 = 0x9804;
pub const PTP_OC_MTP_GetObjPropList: u32 = 0x9805;
pub const PTP_OC_MTP_SetObjPropList: u32 = 0x9806;
pub const PTP_OC_MTP_SendObjectPropList: u32 = 0x9808;
pub const PTP_OC_MTP_GetObjectReferences: u32 = 0x9810;
pub const PTP_OC_MTP_SetObjectReferences: u32 = 0x9811;
pub const PTP_OC_MTP_UpdateDeviceFirmware: u32 = 0x9812;
pub const PTP_OC_MTP_Skip: u32 = 0x9820;
pub const PTP_OC_NIKON_Capture: u32 = 0x90C0;
pub const PTP_OC_NIKON_AfCaptureSDRAM: u32 = 0x90CB;
pub const PTP_OC_NIKON_StartLiveView: u32 = 0x9201;
pub const PTP_OC_NIKON_EndLiveView: u32 = 0x9202;
pub const PTP_OC_NIKON_GetEvent: u32 = 0x90C7;
pub const PTP_OC_CANON_ViewFinderOn: u32 = 0x900B;
pub const PTP_OC_CANON_ViewFinderOff: u32 = 0x900C;
pub const PTP_OC_CANON_InitCaptureInRAM: u32 = 0x901A;
pub const PTP_OC_CANON_GetViewFinderImage: u32 = 0x901D;
pub const PTP_OC_CANON_LockUI: u32 = 0x9004;
pub const PTP_OC_CANON_UnlockUI: u32 = 0x9005;
pub const PTP_OC_CANON_DoNothing: u32 = 0x902F;
pub const PTP_OC_EOS_GetStorageIDs: u32 = 0x9101;
pub const PTP_OC_EOS_GetStorageInfo: u32 = 0x9102;
pub const PTP_OC_EOS_GetObjectInfoEx: u32 = 0x9109;
pub const PTP_OC_EOS_SetDevicePropValueEx: u32 = 0x9110;
pub const PTP_OC_EOS_SetRemoteMode: u32 = 0x9114;
pub const PTP_OC_EOS_SetEventMode: u32 = 0x9115;
pub const PTP_OC_EOS_GetEvent: u32 = 0x9116;
pub const PTP_OC_EOS_PCHDDCapacity: u32 = 0x911A;
pub const PTP_OC_EOS_SetUILock: u32 = 0x911B;
pub const PTP_OC_EOS_ResetUILock: u32 = 0x911C;
pub const PTP_OC_EOS_KeepDeviceOn: u32 = 0x911D;
pub const PTP_OC_EOS_UpdateFirmware: u32 = 0x911F;
pub const PTP_OC_EOS_BulbStart: u32 = 0x9125;
pub const PTP_OC_EOS_BulbEnd: u32 = 0x9126;
pub const PTP_OC_EOS_GetDevicePropValue: u32 = 0x9127;
pub const PTP_OC_EOS_RemoteReleaseOn: u32 = 0x9128;
pub const PTP_OC_EOS_RemoteReleaseOff: u32 = 0x9129;
pub const PTP_OC_EOS_DriveLens: u32 = 0x9155;
pub const PTP_OC_EOS_InitiateViewfinder: u32 = 0x9151;
pub const PTP_OC_EOS_TerminateViewfinder: u32 = 0x9152;
pub const PTP_OC_EOS_GetViewFinderData: u32 = 0x9153;
pub const PTP_OC_EOS_DoAutoFocus: u32 = 0x9154;
pub const PTP_OC_EOS_AfCancel: u32 = 0x9160;
pub const PTP_OC_EOS_SetDefaultSetting: u32 = 0x91BE;
pub const PTP_OC_EOS_EnableEventProc: u32 = 0x9050;
pub const PTP_OC_EOS_ExecuteEventProc: u32 = 0x9052;
pub const PTP_OC_EOS_GetEventProcReturnData: u32 = 0x9053;
pub const PTP_OC_EOS_IsEventProcRunning: u32 = 0x9057;
pub const PTP_OC_EOS_IsNeoKabotanProcMode: u32 = 0x9060;
pub const EOS_DESTINATION_CAM: u32 = 0x2;
pub const EOS_DESTINATION_PC: u32 = 0x4;
pub const EOS_DESTINATION_BOTH: u32 = 0x6;
pub const PTP_RC_Undefined: u32 = 0x2000;
pub const PTP_RC_OK: u32 = 0x2001;
pub const PTP_RC_GeneralError: u32 = 0x2002;
pub const PTP_RC_SessionNotOpen: u32 = 0x2003;
pub const PTP_RC_InvalidTransactionID: u32 = 0x2004;
pub const PTP_RC_OperationNotSupported: u32 = 0x2005;
pub const PTP_RC_ParameterNotSupported: u32 = 0x2006;
pub const PTP_RC_IncompleteTransfer: u32 = 0x2007;
pub const PTP_RC_InvalidStorageId: u32 = 0x2008;
pub const PTP_RC_InvalidObjectHandle: u32 = 0x2009;
pub const PTP_RC_DevicePropNotSupported: u32 = 0x200A;
pub const PTP_RC_InvalidObjectFormatCode: u32 = 0x200B;
pub const PTP_RC_StoreFull: u32 = 0x200C;
pub const PTP_RC_ObjectWriteProtected: u32 = 0x200D;
pub const PTP_RC_StoreReadOnly: u32 = 0x200E;
pub const PTP_RC_AccessDenied: u32 = 0x200F;
pub const PTP_RC_NoThumbnailPresent: u32 = 0x2010;
pub const PTP_RC_SelfTestFailed: u32 = 0x2011;
pub const PTP_RC_PartialDeletion: u32 = 0x2012;
pub const PTP_RC_StoreNotAvailable: u32 = 0x2013;
pub const PTP_RC_SpecByFormatUnsupported: u32 = 0x2014;
pub const PTP_RC_NoValidObjectInfo: u32 = 0x2015;
pub const PTP_RC_InvalidCodeFormat: u32 = 0x2016;
pub const PTP_RC_UnknownVendorCode: u32 = 0x2017;
pub const PTP_RC_CaptureAlreadyTerminated: u32 = 0x2018;
pub const PTP_RC_DeviceBusy: u32 = 0x2019;
pub const PTP_RC_InvalidParentObject: u32 = 0x201A;
pub const PTP_RC_InvalidDevicePropFormat: u32 = 0x201B;
pub const PTP_RC_InvalidDevicePropValue: u32 = 0x201C;
pub const PTP_RC_InvalidParameter: u32 = 0x201D;
pub const PTP_RC_SessionAlreadyOpened: u32 = 0x201E;
pub const PTP_RC_TransactionCanceled: u32 = 0x201F;
pub const PTP_RC_SpecOfDestinationUnsupported: u32 = 0x2020;
pub const PTP_RC_CANON_Unknown: u32 = 0xA001;
pub const PTP_RC_CANON_NotReady: u32 = 0xA102;
pub const PTP_RC_CANON_BatteryLow: u32 = 0xA101;
pub const PTP_RC_UndefinedMTP: u32 = 0xA800;
pub const PTP_RC_InvalidObjPropCode: u32 = 0xA801;
pub const PTP_RC_InvalidObjPropCodeFormat: u32 = 0xA802;
pub const PTP_RC_InvalidObjPropCodeValue: u32 = 0xA803;
pub const PTP_RC_InvalidObjReference: u32 = 0xA804;
pub const PTP_RC_InvalidDataset: u32 = 0xA806;
pub const PTP_RC_GroupSpecUnsupported: u32 = 0xA807;
pub const PTP_RC_DepthSpecUnsupported: u32 = 0xA808;
pub const PTP_RC_ObjectTooLarge: u32 = 0xA809;
pub const PTP_RC_ObjectPropUnsupported: u32 = 0xA80A;
pub const PTP_EC_Undefined: u32 = 0x4000;
pub const PTP_EC_CancelTransaction: u32 = 0x4001;
pub const PTP_EC_ObjectAdded: u32 = 0x4002;
pub const PTP_EC_ObjectRemoved: u32 = 0x4003;
pub const PTP_EC_StoreAdded: u32 = 0x4004;
pub const PTP_EC_StoreRemoved: u32 = 0x4005;
pub const PTP_EC_DevicePropChanged: u32 = 0x4006;
pub const PTP_EC_ObjectInfoChanged: u32 = 0x4007;
pub const PTP_EC_DeviceInfoChanged: u32 = 0x4008;
pub const PTP_EC_RequestObjectTransfer: u32 = 0x4009;
pub const PTP_EC_StoreFull: u32 = 0x400A;
pub const PTP_EC_DeviceReset: u32 = 0x400B;
pub const PTP_EC_StorageInfoChanged: u32 = 0x400C;
pub const PTP_EC_CaptureComplete: u32 = 0x400D;
pub const PTP_EC_UnreportedStatus: u32 = 0x400E;
pub const PTP_EC_Canon_RequestObjectTransfer: u32 = 0xC009;
pub const PTP_EC_EOS_RequestGetEvent: u32 = 0xC101;
pub const PTP_EC_EOS_ObjectAddedEx: u32 = 0xC181;
pub const PTP_EC_EOS_ObjectRemoved: u32 = 0xC182;
pub const PTP_EC_EOS_RequestGetObjectInfoEx: u32 = 0xC183;
pub const PTP_EC_EOS_StorageStatusChanged: u32 = 0xC184;
pub const PTP_EC_EOS_StorageInfoChanged: u32 = 0xC185;
pub const PTP_EC_EOS_RequestObjectTransfer: u32 = 0xc186;
pub const PTP_EC_EOS_ObjectInfoChangedEx: u32 = 0xC187;
pub const PTP_EC_EOS_ObjectContentChanged: u32 = 0xC188;
pub const PTP_EC_EOS_PropValueChanged: u32 = 0xC189;
pub const PTP_EC_EOS_AvailListChanged: u32 = 0xC18A;
pub const PTP_EC_EOS_CameraStatusChanged: u32 = 0xC18B;
pub const PTP_EC_EOS_WillSoonShutdown: u32 = 0xC18D;
pub const PTP_EC_EOS_ShutdownTimerUpdated: u32 = 0xC18E;
pub const PTP_EC_EOS_RequestCancelTransfer: u32 = 0xC18F;
pub const PTP_EC_EOS_RequestObjectTransferDT: u32 = 0xC190;
pub const PTP_EC_EOS_RequestCancelTransferDT: u32 = 0xC191;
pub const PTP_EC_EOS_StoreAdded: u32 = 0xC192;
pub const PTP_EC_EOS_StoreRemoved: u32 = 0xC193;
pub const PTP_EC_EOS_BulbExposureTime: u32 = 0xC194;
pub const PTP_EC_EOS_RecordingTime: u32 = 0xC195;
pub const PTP_EC_EOS_RequestObjectTransferTS: u32 = 0xC1A2;
pub const PTP_EC_EOS_AfResult: u32 = 0xC1A3;
pub const PTP_EC_EOS_InfoCheckComplete: u32 = 0xC1A4;
pub const PTP_EC_Nikon_ObjectAddedInSDRAM: u32 = 0xC101;
pub const PTP_EC_Nikon_CaptureCompleteRecInSdram: u32 = 0xC102;
pub const PTP_OF_Undefined: u32 = 0x3000;
pub const PTP_OF_Association: u32 = 0x3001;
pub const PTP_OF_Script: u32 = 0x3002;
pub const PTP_OF_Executable: u32 = 0x3003;
pub const PTP_OF_Text: u32 = 0x3004;
pub const PTP_OF_HTML: u32 = 0x3005;
pub const PTP_OF_DPOF: u32 = 0x3006;
pub const PTP_OF_AIFF: u32 = 0x3007;
pub const PTP_OF_WAV: u32 = 0x3008;
pub const PTP_OF_MP3: u32 = 0x3009;
pub const PTP_OF_AVI: u32 = 0x300A;
pub const PTP_OF_MPEG: u32 = 0x300B;
pub const PTP_OF_ASF: u32 = 0x300C;
pub const PTP_OF_MOV: u32 = 0x300D;
pub const PTP_OF_JPEG: u32 = 0x3801;
pub const PTP_OF_TIFF_EP: u32 = 0x3802;
pub const PTP_OF_FlashPix: u32 = 0x3803;
pub const PTP_OF_BMP: u32 = 0x3804;
pub const PTP_OF_CIFF: u32 = 0x3805;
pub const PTP_OF_Reserved2: u32 = 0x3806;
pub const PTP_OF_GIF: u32 = 0x3807;
pub const PTP_OF_JFIF: u32 = 0x3808;
pub const PTP_OF_PCD: u32 = 0x3809;
pub const PTP_OF_PICT: u32 = 0x380A;
pub const PTP_OF_PNG: u32 = 0x380B;
pub const PTP_OF_Reserved1: u32 = 0x380C;
pub const PTP_OF_TIFF: u32 = 0x380D;
pub const PTP_OF_TIFF_IT: u32 = 0x380E;
pub const PTP_OF_JP2: u32 = 0x380F;
pub const PTP_OF_JPX: u32 = 0x3810;
pub const PTP_OF_Firmware: u32 = 0xB802;
pub const PTP_OF_WIF: u32 = 0xB881;
pub const PTP_OF_Audio: u32 = 0xB900;
pub const PTP_OF_WMA: u32 = 0xb901;
pub const PTP_OF_OGG: u32 = 0xb902;
pub const PTP_OF_AAC: u32 = 0xb903;
pub const PTP_OF_Audible: u32 = 0xb904;
pub const PTP_OF_FLAC: u32 = 0xb906;
pub const PTP_OF_SamsungPlaylist: u32 = 0xb909;
pub const PTP_OF_Video: u32 = 0xb980;
pub const PTP_OF_WMV: u32 = 0xb981;
pub const PTP_OF_MP4: u32 = 0xb982;
pub const PTP_OF_3GP: u32 = 0xb984;
pub const PTP_OF_MP2: u32 = 0xb983;
pub const PTP_OPC_StorageID: u32 = 0xDC01;
pub const PTP_OPC_ObjectFormat: u32 = 0xDC02;
pub const PTP_OPC_ProtectionStatus: u32 = 0xDC03;
pub const PTP_OPC_ObjectSize: u32 = 0xDC04;
pub const PTP_OPC_AssociationType: u32 = 0xDC05;
pub const PTP_OPC_AssociationDesc: u32 = 0xDC06;
pub const PTP_OPC_ObjectFileName: u32 = 0xDC07;
pub const PTP_OPC_DateCreated: u32 = 0xDC08;
pub const PTP_OPC_DateModified: u32 = 0xDC09;
pub const PTP_OPC_Keywords: u32 = 0xDC0A;
pub const PTP_OPC_ParentObject: u32 = 0xDC0B;
pub const PTP_OPC_AllowedFolderContents: u32 = 0xDC0C;
pub const PTP_OPC_Hidden: u32 = 0xDC0D;
pub const PTP_OPC_SystemObject: u32 = 0xDC0E;
pub const PTP_OPC_PersistantUniqueObjectIdentifier: u32 = 0xDC41;
pub const PTP_OPC_SyncID: u32 = 0xDC42;
pub const PTP_OPC_PropertyBag: u32 = 0xDC43;
pub const PTP_OPC_Name: u32 = 0xDC44;
pub const PTP_OPC_CreatedBy: u32 = 0xDC45;
pub const PTP_OPC_Artist: u32 = 0xDC46;
pub const PTP_OPC_DateAuthored: u32 = 0xDC47;
pub const PTP_OPC_Description: u32 = 0xDC48;
pub const PTP_OPC_URLReference: u32 = 0xDC49;
pub const PTP_OPC_LanguageLocale: u32 = 0xDC4A;
pub const PTP_OPC_CopyrightInformation: u32 = 0xDC4B;
pub const PTP_OPC_Source: u32 = 0xDC4C;
pub const PTP_OPC_OriginLocation: u32 = 0xDC4D;
pub const PTP_OPC_DateAdded: u32 = 0xDC4E;
pub const PTP_OPC_NonConsumable: u32 = 0xDC4F;
pub const PTP_OPC_CorruptOrUnplayable: u32 = 0xDC50;
pub const PTP_OPC_ProducerSerialNumber: u32 = 0xDC51;
pub const PTP_OPC_RepresentativeSampleFormat: u32 = 0xDC81;
pub const PTP_OPC_RepresentativeSampleSize: u32 = 0xDC82;
pub const PTP_OPC_RepresentativeSampleHeight: u32 = 0xDC83;
pub const PTP_OPC_RepresentativeSampleWidth: u32 = 0xDC84;
pub const PTP_OPC_RepresentativeSampleDuration: u32 = 0xDC85;
pub const PTP_OPC_RepresentativeSampleData: u32 = 0xDC86;
pub const PTP_OPC_Width: u32 = 0xDC87;
pub const PTP_OPC_Height: u32 = 0xDC88;
pub const PTP_OPC_Duration: u32 = 0xDC89;
pub const PTP_OPC_Rating: u32 = 0xDC8A;
pub const PTP_OPC_Track: u32 = 0xDC8B;
pub const PTP_OPC_Genre: u32 = 0xDC8C;
pub const PTP_OPC_Credits: u32 = 0xDC8D;
pub const PTP_OPC_Lyrics: u32 = 0xDC8E;
pub const PTP_OPC_SubscriptionContentID: u32 = 0xDC8F;
pub const PTP_OPC_ProducedBy: u32 = 0xDC90;
pub const PTP_OPC_UseCount: u32 = 0xDC91;
pub const PTP_OPC_SkipCount: u32 = 0xDC92;
pub const PTP_OPC_LastAccessed: u32 = 0xDC93;
pub const PTP_OPC_ParentalRating: u32 = 0xDC94;
pub const PTP_OPC_MetaGenre: u32 = 0xDC95;
pub const PTP_OPC_Composer: u32 = 0xDC96;
pub const PTP_OPC_EffectiveRating: u32 = 0xDC97;
pub const PTP_OPC_Subtitle: u32 = 0xDC98;
pub const PTP_OPC_OriginalReleaseDate: u32 = 0xDC99;
pub const PTP_OPC_AlbumName: u32 = 0xDC9A;
pub const PTP_OPC_AlbumArtist: u32 = 0xDC9B;
pub const PTP_OPC_Mood: u32 = 0xDC9C;
pub const PTP_OPC_DRMStatus: u32 = 0xDC9D;
pub const PTP_OPC_SubDescription: u32 = 0xDC9E;
pub const PTP_OPC_IsCropped: u32 = 0xDCD1;
pub const PTP_OPC_IsColorCorrected: u32 = 0xDCD2;
pub const PTP_OPC_ImageBitDepth: u32 = 0xDCD3;
pub const PTP_OPC_Fnumber: u32 = 0xDCD4;
pub const PTP_OPC_ExposureTime: u32 = 0xDCD5;
pub const PTP_OPC_ExposureIndex: u32 = 0xDCD6;
pub const PTP_OPC_DisplayName: u32 = 0xDCE0;
pub const PTP_OPC_BodyText: u32 = 0xDCE1;
pub const PTP_OPC_Subject: u32 = 0xDCE2;
pub const PTP_OPC_Priority: u32 = 0xDCE3;
pub const PTP_OPC_GivenName: u32 = 0xDD00;
pub const PTP_OPC_MiddleNames: u32 = 0xDD01;
pub const PTP_OPC_FamilyName: u32 = 0xDD02;
pub const PTP_OPC_Prefix: u32 = 0xDD03;
pub const PTP_OPC_Suffix: u32 = 0xDD04;
pub const PTP_OPC_PhoneticGivenName: u32 = 0xDD05;
pub const PTP_OPC_PhoneticFamilyName: u32 = 0xDD06;
pub const PTP_OPC_EmailPrimary: u32 = 0xDD07;
pub const PTP_OPC_EmailPersonal1: u32 = 0xDD08;
pub const PTP_OPC_EmailPersonal2: u32 = 0xDD09;
pub const PTP_OPC_EmailBusiness1: u32 = 0xDD0A;
pub const PTP_OPC_EmailBusiness2: u32 = 0xDD0B;
pub const PTP_OPC_EmailOthers: u32 = 0xDD0C;
pub const PTP_OPC_PhoneNumberPrimary: u32 = 0xDD0D;
pub const PTP_OPC_PhoneNumberPersonal: u32 = 0xDD0E;
pub const PTP_OPC_PhoneNumberPersonal2: u32 = 0xDD0F;
pub const PTP_OPC_PhoneNumberBusiness: u32 = 0xDD10;
pub const PTP_OPC_PhoneNumberBusiness2: u32 = 0xDD11;
pub const PTP_OPC_PhoneNumberMobile: u32 = 0xDD12;
pub const PTP_OPC_PhoneNumberMobile2: u32 = 0xDD13;
pub const PTP_OPC_FaxNumberPrimary: u32 = 0xDD14;
pub const PTP_OPC_FaxNumberPersonal: u32 = 0xDD15;
pub const PTP_OPC_FaxNumberBusiness: u32 = 0xDD16;
pub const PTP_OPC_PagerNumber: u32 = 0xDD17;
pub const PTP_OPC_PhoneNumberOthers: u32 = 0xDD18;
pub const PTP_OPC_PrimaryWebAddress: u32 = 0xDD19;
pub const PTP_OPC_PersonalWebAddress: u32 = 0xDD1A;
pub const PTP_OPC_BusinessWebAddress: u32 = 0xDD1B;
pub const PTP_OPC_InstantMessengerAddress: u32 = 0xDD1C;
pub const PTP_OPC_InstantMessengerAddress2: u32 = 0xDD1D;
pub const PTP_OPC_InstantMessengerAddress3: u32 = 0xDD1E;
pub const PTP_OPC_PostalAddressPersonalFull: u32 = 0xDD1F;
pub const PTP_OPC_PostalAddressPersonalFullLine1: u32 = 0xDD20;
pub const PTP_OPC_PostalAddressPersonalFullLine2: u32 = 0xDD21;
pub const PTP_OPC_PostalAddressPersonalFullCity: u32 = 0xDD22;
pub const PTP_OPC_PostalAddressPersonalFullRegion: u32 = 0xDD23;
pub const PTP_OPC_PostalAddressPersonalFullPostalCode: u32 = 0xDD24;
pub const PTP_OPC_PostalAddressPersonalFullCountry: u32 = 0xDD25;
pub const PTP_OPC_PostalAddressBusinessFull: u32 = 0xDD26;
pub const PTP_OPC_PostalAddressBusinessLine1: u32 = 0xDD27;
pub const PTP_OPC_PostalAddressBusinessLine2: u32 = 0xDD28;
pub const PTP_OPC_PostalAddressBusinessCity: u32 = 0xDD29;
pub const PTP_OPC_PostalAddressBusinessRegion: u32 = 0xDD2A;
pub const PTP_OPC_PostalAddressBusinessPostalCode: u32 = 0xDD2B;
pub const PTP_OPC_PostalAddressBusinessCountry: u32 = 0xDD2C;
pub const PTP_OPC_PostalAddressOtherFull: u32 = 0xDD2D;
pub const PTP_OPC_PostalAddressOtherLine1: u32 = 0xDD2E;
pub const PTP_OPC_PostalAddressOtherLine2: u32 = 0xDD2F;
pub const PTP_OPC_PostalAddressOtherCity: u32 = 0xDD30;
pub const PTP_OPC_PostalAddressOtherRegion: u32 = 0xDD31;
pub const PTP_OPC_PostalAddressOtherPostalCode: u32 = 0xDD32;
pub const PTP_OPC_PostalAddressOtherCountry: u32 = 0xDD33;
pub const PTP_OPC_OrganizationName: u32 = 0xDD34;
pub const PTP_OPC_PhoneticOrganizationName: u32 = 0xDD35;
pub const PTP_OPC_Role: u32 = 0xDD36;
pub const PTP_OPC_Birthdate: u32 = 0xDD37;
pub const PTP_OPC_MessageTo: u32 = 0xDD40;
pub const PTP_OPC_MessageCC: u32 = 0xDD41;
pub const PTP_OPC_MessageBCC: u32 = 0xDD42;
pub const PTP_OPC_MessageRead: u32 = 0xDD43;
pub const PTP_OPC_MessageReceivedTime: u32 = 0xDD44;
pub const PTP_OPC_MessageSender: u32 = 0xDD45;
pub const PTP_OPC_ActivityBeginTime: u32 = 0xDD50;
pub const PTP_OPC_ActivityEndTime: u32 = 0xDD51;
pub const PTP_OPC_ActivityLocation: u32 = 0xDD52;
pub const PTP_OPC_ActivityRequiredAttendees: u32 = 0xDD54;
pub const PTP_OPC_ActivityOptionalAttendees: u32 = 0xDD55;
pub const PTP_OPC_ActivityResources: u32 = 0xDD56;
pub const PTP_OPC_ActivityAccepted: u32 = 0xDD57;
pub const PTP_OPC_Owner: u32 = 0xDD5D;
pub const PTP_OPC_Editor: u32 = 0xDD5E;
pub const PTP_OPC_Webmaster: u32 = 0xDD5F;
pub const PTP_OPC_URLSource: u32 = 0xDD60;
pub const PTP_OPC_URLDestination: u32 = 0xDD61;
pub const PTP_OPC_TimeBookmark: u32 = 0xDD62;
pub const PTP_OPC_ObjectBookmark: u32 = 0xDD63;
pub const PTP_OPC_ByteBookmark: u32 = 0xDD64;
pub const PTP_OPC_LastBuildDate: u32 = 0xDD70;
pub const PTP_OPC_TimetoLive: u32 = 0xDD71;
pub const PTP_OPC_MediaGUID: u32 = 0xDD72;
pub const PTP_OPC_TotalBitRate: u32 = 0xDE91;
pub const PTP_OPC_BitRateType: u32 = 0xDE92;
pub const PTP_OPC_SampleRate: u32 = 0xDE93;
pub const PTP_OPC_NumberOfChannels: u32 = 0xDE94;
pub const PTP_OPC_AudioBitDepth: u32 = 0xDE95;
pub const PTP_OPC_ScanDepth: u32 = 0xDE97;
pub const PTP_OPC_AudioWAVECodec: u32 = 0xDE99;
pub const PTP_OPC_AudioBitRate: u32 = 0xDE9A;
pub const PTP_OPC_VideoFourCCCodec: u32 = 0xDE9B;
pub const PTP_OPC_VideoBitRate: u32 = 0xDE9C;
pub const PTP_OPC_FramesPerThousandSeconds: u32 = 0xDE9D;
pub const PTP_OPC_KeyFrameDistance: u32 = 0xDE9E;
pub const PTP_OPC_BufferSize: u32 = 0xDE9F;
pub const PTP_OPC_EncodingQuality: u32 = 0xDEA0;
pub const PTP_OPC_EncodingProfile: u32 = 0xDEA1;
pub const PTP_OPC_BuyFlag: u32 = 0xD901;
pub const PTP_OF_CANON_CRW: u32 = 0xb101;
pub const PTP_OF_RAW: u32 = 0xb103;
pub const PTP_OF_CANON_MOV: u32 = 0xb104;
pub const PTP_AT_Folder: u32 = 0x1;
pub const PTP_AT_Album: u32 = 0x1;
pub const PTP_DPC_BatteryLevel: u32 = 0x5001;
pub const PTP_DPC_FunctionalMode: u32 = 0x5002;
pub const PTP_DPC_ImageSize: u32 = 0x5003;
pub const PTP_DPC_CompressionSetting: u32 = 0x5004;
pub const PTP_DPC_WhiteBalance: u32 = 0x5005;
pub const PTP_DPC_RGBGain: u32 = 0x5006;
pub const PTP_DPC_FNumber: u32 = 0x5007;
pub const PTP_DPC_FocalLength: u32 = 0x5008;
pub const PTP_DPC_FocalDistance: u32 = 0x5009;
pub const PTP_DPC_FocusMode: u32 = 0x500A;
pub const PTP_DPC_ExposureMeteringMode: u32 = 0x500B;
pub const PTP_DPC_FlashMode: u32 = 0x500C;
pub const PTP_DPC_ExposureTime: u32 = 0x500D;
pub const PTP_DPC_ExposureProgramMode: u32 = 0x500E;
pub const PTP_DPC_ExposureIndex: u32 = 0x500F;
pub const PTP_DPC_ExposureBiasCompensation: u32 = 0x5010;
pub const PTP_DPC_DateTime: u32 = 0x5011;
pub const PTP_DPC_CaptureDelay: u32 = 0x5012;
pub const PTP_DPC_StillCaptureMode: u32 = 0x5013;
pub const PTP_DPC_Contrast: u32 = 0x5014;
pub const PTP_DPC_Sharpness: u32 = 0x5015;
pub const PTP_DPC_DigitalZoom: u32 = 0x5016;
pub const PTP_DPC_EffectMode: u32 = 0x5017;
pub const PTP_DPC_BurstNumber: u32 = 0x5018;
pub const PTP_DPC_BurstInterval: u32 = 0x5019;
pub const PTP_DPC_TimelapseNumber: u32 = 0x501A;
pub const PTP_DPC_TimelapseInterval: u32 = 0x501B;
pub const PTP_DPC_FocusMeteringMode: u32 = 0x501C;
pub const PTP_DPC_UploadURL: u32 = 0x501D;
pub const PTP_DPC_Artist: u32 = 0x501E;
pub const PTP_DPC_CopyrightInfo: u32 = 0x501F;
pub const PTP_DPC_SupportedStreams: u32 = 0x5020;
pub const PTP_DPC_EnabledStreams: u32 = 0x5021;
pub const PTP_DPC_VideoFormat: u32 = 0x5022;
pub const PTP_DPC_VideoResolution: u32 = 0x5023;
pub const PTP_DPC_VideoQuality: u32 = 0x5024;
pub const PTP_DPC_VideoFrameRate: u32 = 0x5025;
pub const PTP_DPC_VideoContrast: u32 = 0x5026;
pub const PTP_DPC_VideoBrightness: u32 = 0x5027;
pub const PTP_DPC_AudioFormat: u32 = 0x5028;
pub const PTP_DPC_AudioBitrate: u32 = 0x5029;
pub const PTP_DPC_AudioSamplingRate: u32 = 0x502A;
pub const PTP_DPC_AudioBitPerSample: u32 = 0x502B;
pub const PTP_DPC_AudioVolume: u32 = 0x502C;
pub const PTP_DPC_CANON_BeepCode: u32 = 0xD001;
pub const PTP_DPC_CANON_ViewFinderMode: u32 = 0xD003;
pub const PTP_DPC_CANON_ImageQuality: u32 = 0xD006;
pub const PTP_DPC_CANON_ImageSize: u32 = 0xD008;
pub const PTP_DPC_CANON_FlashMode: u32 = 0xD00a;
pub const PTP_DPC_CANON_TvAvSetting: u32 = 0xD00c;
pub const PTP_DPC_CANON_MeteringMode: u32 = 0xd010;
pub const PTP_DPC_CANON_MacroMode: u32 = 0xd011;
pub const PTP_DPC_CANON_FocusingPoint: u32 = 0xd012;
pub const PTP_DPC_CANON_WhiteBalance: u32 = 0xd013;
pub const PTP_DPC_CANON_AFMode: u32 = 0xD015;
pub const PTP_DPC_CANON_Contrast: u32 = 0xD017;
pub const PTP_DPC_CANON_ISOSpeed: u32 = 0xd01c;
pub const PTP_DPC_CANON_Aperture: u32 = 0xd01c;
pub const PTP_DPC_CANON_ShutterSpeed: u32 = 0xd01e;
pub const PTP_DPC_CANON_ExpComp: u32 = 0xd01f;
pub const PTP_DPC_CANON_Zoom: u32 = 0xd02a;
pub const PTP_DPC_CANON_SizeQuality: u32 = 0xd02c;
pub const PTP_DPC_CANON_FlashMemory: u32 = 0xd031;
pub const PTP_DPC_CANON_CameraModel: u32 = 0xd032;
pub const PTP_DPC_CANON_CameraOwner: u32 = 0xd033;
pub const PTP_DPC_CANON_UnixTime: u32 = 0xd032;
pub const PTP_DPC_CANON_ViewFinderOut: u32 = 0xD036;
pub const PTP_DPC_CANON_RealImageWidth: u32 = 0xD039;
pub const PTP_DPC_CANON_PhotoEffect: u32 = 0xD040;
pub const PTP_DPC_CANON_AssistLight: u32 = 0xD041;
pub const PTP_DPC_EOS_Aperture: u32 = 0xD101;
pub const PTP_DPC_EOS_ShutterSpeed: u32 = 0xD102;
pub const PTP_DPC_EOS_ISOSpeed: u32 = 0xD103;
pub const PTP_DPC_EOS_ExpCompensation: u32 = 0xD104;
pub const PTP_DPC_EOS_AutoExposureMode: u32 = 0xD105;
pub const PTP_DPC_EOS_DriveMode: u32 = 0xD106;
pub const PTP_DPC_EOS_MeteringMode: u32 = 0xD107;
pub const PTP_DPC_EOS_FocusMode: u32 = 0xD108;
pub const PTP_DPC_EOS_WhiteBalance: u32 = 0xD109;
pub const PTP_DPC_EOS_ColorTemperature: u32 = 0xD10A;
pub const PTP_DPC_EOS_WhiteBalanceAdjustA: u32 = 0xD10B;
pub const PTP_DPC_EOS_WhiteBalanceAdjustB: u32 = 0xD10C;
pub const PTP_DPC_EOS_WhiteBalanceXA: u32 = 0xD10D;
pub const PTP_DPC_EOS_WhiteBalanceXB: u32 = 0xD10E;
pub const PTP_DPC_EOS_ColorSpace: u32 = 0xD10F;
pub const PTP_DPC_EOS_PictureStyle: u32 = 0xD110;
pub const PTP_DPC_EOS_BatteryPower: u32 = 0xD111;
pub const PTP_DPC_EOS_BatterySelect: u32 = 0xD112;
pub const PTP_DPC_EOS_CameraTime: u32 = 0xD113;
pub const PTP_DPC_EOS_Owner: u32 = 0xD115;
pub const PTP_DPC_EOS_ModelID: u32 = 0xD116;
pub const PTP_DPC_EOS_PTPExtensionVersion: u32 = 0xD119;
pub const PTP_DPC_EOS_DPOFVersion: u32 = 0xD11A;
pub const PTP_DPC_EOS_AvailableShots: u32 = 0xD11B;
pub const PTP_DPC_EOS_CaptureDestination: u32 = 0xD11C;
pub const PTP_DPC_EOS_CurrentFolder: u32 = 0xD11F;
pub const PTP_DPC_EOS_ImageFormat: u32 = 0xD120;
pub const PTP_DPC_EOS_ImageFormatCF: u32 = 0xD121;
pub const PTP_DPC_EOS_ImageFormatSD: u32 = 0xD122;
pub const PTP_DPC_EOS_ImageFormatExtHD: u32 = 0xD123;
pub const PTP_DPC_EOS_AEModeDial: u32 = 0xD138;
pub const PTP_DPC_EOS_ShutterCounter: u32 = 0xD1AC;
pub const PTP_DPC_EOS_VF_Output: u32 = 0xD1B0;
pub const PTP_DPC_EOS_EVFMode: u32 = 0xD1B1;
pub const PTP_DPC_EOS_DOFPreview: u32 = 0xD1B2;
pub const PTP_DPC_EOS_VFSharp: u32 = 0xD1B3;
pub const PTP_DPC_EOS_EVFWBMode: u32 = 0xD1B4;
pub const PTP_DPC_EOS_FocusInfoEx: u32 = 0xD1D3;
pub const PTP_OC_ML_LiveBmpRam: u32 = 0x9996;
pub const PTP_OC_ML_Live360x240: u32 = 0x9997;
pub const PTP_OC_MagicLantern: u32 = 0x9998;
pub const PTP_OC_CHDK: u32 = 0x9999;
pub const PTP_ST_Undefined: u32 = 0x0;
pub const PTP_ST_FixedROM: u32 = 0x1;
pub const PTP_ST_RemovableROM: u32 = 0x2;
pub const PTP_ST_FixedRAM: u32 = 0x3;
pub const PTP_ST_RemovableRAM: u32 = 0x4;
pub const PTP_FT_Undefined: u32 = 0x0;
pub const PTP_FT_GenericFlat: u32 = 0x1;
pub const PTP_FT_GenericHei: u32 = 0x2;
pub const PTP_FT_DCF: u32 = 0x3;
pub const PTP_AC_ReadWrite: u32 = 0x0;
pub const PTP_AC_Read: u32 = 0x1;
pub const PTP_AC_ReadDelete: u32 = 0x2;
pub const PTP_TC_UNDEF: u32 = 0x0;
pub const PTP_TC_INT8: u32 = 0x1;
pub const PTP_TC_UINT8: u32 = 0x2;
pub const PTP_TC_INT16: u32 = 0x3;
pub const PTP_TC_UINT16: u32 = 0x4;
pub const PTP_TC_INT32: u32 = 0x5;
pub const PTP_TC_UINT32: u32 = 0x6;
pub const PTP_TC_INT64: u32 = 0x7;
pub const PTP_TC_UINT64: u32 = 0x8;
pub const PTP_TC_INT128: u32 = 0x9;
pub const PTP_TC_UINT128: u32 = 0xA;
pub const PTP_TC_UINT8ARRAY: u32 = 0x4002;
pub const PTP_TC_UINT16ARRAY: u32 = 0x4004;
pub const PTP_TC_UINT32ARRAY: u32 = 0x4006;
pub const PTP_TC_UINT64ARRAY: u32 = 0x4008;
pub const PTP_TC_STRING: u32 = 0xFFFF;
pub const PTP_NoForm: u32 = 0x0;
pub const PTP_RangeForm: u32 = 0x1;
pub const PTP_EnumerationForm: u32 = 0x2;
pub const PTP_DateTimeForm: u32 = 0x3;
pub const PTP_FixedLengthArrayForm: u32 = 0x4;
pub const PTP_RegularExpressionForm: u32 = 0x5;
pub const PTP_ByteArrayForm: u32 = 0x6;
pub const PTP_LongStringForm: u32 = 0xFF;
pub const PTP_WB_Undefined: u32 = 0x0;
pub const PTP_WB_Manual: u32 = 0x1;
pub const PTP_WB_Automatic: u32 = 0x2;
pub const PTP_WB_Daylight: u32 = 0x4;
pub const PTP_WB_Florescent: u32 = 0x5;
pub const PTP_WB_Tungsten: u32 = 0x5;
pub const PTP_WB_Flash: u32 = 0x7;
pub const PTPIP_INIT_COMMAND_REQ: u32 = 0x1;
pub const PTPIP_INIT_COMMAND_ACK: u32 = 0x2;
pub const PTPIP_INIT_EVENT_REQ: u32 = 0x3;
pub const PTPIP_INIT_EVENT_ACK: u32 = 0x4;
pub const PTPIP_INIT_FAIL: u32 = 0x5;
pub const PTPIP_COMMAND_REQUEST: u32 = 0x6;
pub const PTPIP_COMMAND_RESPONSE: u32 = 0x7;
pub const PTPIP_EVENT: u32 = 0x8;
pub const PTPIP_DATA_PACKET_START: u32 = 0x9;
pub const PTPIP_DATA_PACKET: u32 = 0xA;
pub const PTPIP_CANCEL_TRANSACTION: u32 = 0xB;
pub const PTPIP_DATA_PACKET_END: u32 = 0xC;
pub const PTPIP_PING: u32 = 0xD;
pub const PTPIP_PONG: u32 = 0xE;
pub const USB_VENDOR_CANON: u32 = 0x4A9;
pub const PTP_IP_PORT: u32 = 15740;
pub const PTP_CLASS_ID: u32 = 6;
pub const MTP_REQ_CANCEL: u32 = 0x64;
pub const MTP_REQ_GET_EXT_EVENT_DATA: u32 = 0x65;
pub const USB_REQ_RESET: u32 = 0x66;
pub const USB_REQ_STATUS: u32 = 0x67;
pub const USB_REQ_GET_STATUS: u32 = 0x00;
pub const USB_REQ_CLEAR_FEATURE: u32 = 0x01;
pub const USB_REQ_SET_FEATURE: u32 = 0x03;
pub const USB_DP_HTD: u32 = 0x0;
pub const USB_DP_DTH: u32 = 0x80;
pub const USB_RECIP_DEVICE: u32 = 0x00;
pub const USB_RECIP_INTERFACE: u32 = 0x01;
pub const USB_RECIP_ENDPOINT: u32 = 0x02;
pub const USB_TYPE_CLASS: u32 = 0x20;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PtpBulkContainer {
    pub length: u32,
    pub r#type: u16,
    pub code: u16,
    pub transaction: u32,
    pub params: [u32; 5],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PtpEventContainer {
    pub length: u32,
    pub r#type: u16,
    pub code: u16,
    pub transaction: u32,
    pub params: [u32; 3],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PtpIpHeader {
    pub length: u32,
    pub r#type: u32,
    pub params: [u32; 3],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PtpIpRequestContainer {
    pub length: u32,
    pub r#type: u32,
    pub data_phase: u32,
    pub code: u16,
    pub transaction: u32,
    pub params: [u32; 5],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PtpIpResponseContainer {
    pub length: u32,
    pub r#type: u32,
    pub code: u16,
    pub transaction: u32,
    pub params: [u32; 5],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PtpIpStartDataPacket {
    pub length: u32,
    pub r#type: u32,
    pub transaction: u32,
    pub payload_length: u64,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PtpIpEndDataPacket {
    pub length: u32,
    pub r#type: u32,
    pub transaction: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PtpIpInitPacket {
    pub length: u32,
    pub r#type: u32,
    pub guid1: u32,
    pub guid2: u32,
    pub guid3: u32,
    pub guid4: u32,
    pub device_name: [std::ffi::c_char; 8],
    pub major_ver: u16,
    pub minor_ver: u16,
}
