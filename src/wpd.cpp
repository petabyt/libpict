// Windows Portable Devices PTP backend
// WPD HRESULT Error codes: https://learn.microsoft.com/en-us/windows/win32/wpd_sdk/error-constants
// Copyright 2023 Daniel Cook
#include <windows.h>
#include <conio.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <assert.h>
#include <time.h>
#include <objbase.h>
#include <initguid.h>
#include <portabledeviceapi.h>
#include <portabledevice.h>
#include <cstdint>
#include <limits.h>
#include "libpict.h"
#include "ptp.h"

#define CLIENT_MAJOR_VER	1
#define CLIENT_MINOR_VER	0
#define CLIENT_REVISION		0

// Polyfill for MinGW
DEFINE_PROPERTYKEY(WPD_COMMAND_MTP_EXT_GET_SUPPORTED_VENDOR_OPCODES, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 11);
DEFINE_PROPERTYKEY(WPD_COMMAND_MTP_EXT_EXECUTE_COMMAND_WITHOUT_DATA_PHASE, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 12);
DEFINE_PROPERTYKEY(WPD_COMMAND_MTP_EXT_EXECUTE_COMMAND_WITH_DATA_TO_READ, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 13);
DEFINE_PROPERTYKEY(WPD_COMMAND_MTP_EXT_EXECUTE_COMMAND_WITH_DATA_TO_WRITE, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 14);
DEFINE_PROPERTYKEY(WPD_COMMAND_MTP_EXT_END_DATA_TRANSFER, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 17);
DEFINE_PROPERTYKEY(WPD_COMMAND_MTP_EXT_GET_VENDOR_EXTENSION_DESCRIPTION, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 18);
DEFINE_PROPERTYKEY(WPD_COMMAND_MTP_EXT_READ_DATA, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 15);
DEFINE_PROPERTYKEY(WPD_COMMAND_MTP_EXT_WRITE_DATA, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 16);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_OPERATION_CODE, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1001);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_OPERATION_PARAMS, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1002);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_RESPONSE_CODE, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1003);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_RESPONSE_PARAMS, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1004);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_TRANSFER_TOTAL_DATA_SIZE, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1007);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_OPTIMAL_TRANSFER_BUFFER_SIZE, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1013);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_TRANSFER_CONTEXT, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1006);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_TRANSFER_NUM_BYTES_TO_READ, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1008);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_TRANSFER_NUM_BYTES_READ, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1009);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_TRANSFER_NUM_BYTES_TO_WRITE, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1010);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_TRANSFER_NUM_BYTES_WRITTEN, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1011);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_TRANSFER_DATA, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1012);
DEFINE_PROPERTYKEY(WPD_PROPERTY_MTP_EXT_VENDOR_OPERATION_CODES, 0x4d545058, 0x1a2e, 0x4106, 0xa3, 0x57, 0x77, 0x1e, 0x8, 0x19, 0xfc, 0x56, 1005);

struct PtpCommPriv {
	IPortableDevice *pDevice;
	IPortableDeviceValues *spResults;
	IPortableDeviceValues *pDevValues;
	IPortableDeviceValues *pClientInformation;
	wchar_t *device_path;
};

struct LibWPDDescriptor {
	int product_id;
	int vendor_id;
};

static int wpd_parse_io_path(const wchar_t *path, struct LibWPDDescriptor *d) {
	int len = wcslen(path);
	if (len < 30) {
		return -1;
	}
	
	if (wcsncmp(L"\\\\?\\usb", path, 7)) {
		return -1;
	}

	int of = 7;

	if (path[of] != L'#') {
		return -2;
	}
	of++;

	for (int i = 0; i < 2; i++) {
		if (path[of] == L'&') of++;
	
		if (i == 0) {
			if (wcsncmp(L"vid_", &path[of], 4)) {
				return -1;
			}
		} else if (i == 1) {
			if (wcsncmp(L"pid_", &path[of], 4)) {
				return -1;
			}
		}
		of += 4;

		uint32_t id = 0;

		while (1) {
			char c = (char)path[of];
			if (c >= '0' && c <= '9') {
				id *= 16;
				id += c - '0';
			} else if (c >= 'a' && c <= 'z') {
				id *= 16;
				id += c - 'a' + 10;
			} else {
				break;
			}
			of++;
		}

		if (i == 0) {
			d->vendor_id = id;
		} else if (i == 1) {
			d->product_id = id;
		}
		if (path[of] == L'#') {
			break;
		}
	}

	return 0;
}

int ptp_comm_init(struct PtpRuntime *r) {
	// We are not using low-level I/O operations, so this is never used
	r->max_packet_size = 512;

	if (r->comm_priv != NULL) return 0;

	r->comm_priv = (struct PtpCommPriv *)calloc(1, sizeof(struct PtpCommPriv));
	if (!r->comm_priv) { return PTP_OUT_OF_MEM; }

	HRESULT hr = CoInitializeEx(NULL, COINIT_MULTITHREADED);
	if (FAILED(hr)) {
		ptp_error_log(r, "Couldn't coinitialize hr=%d err=%d\n", hr, GetLastError());
		free(r->comm_priv);
		r->comm_priv = NULL;
		return 1;
	}
	
	return 0;
}

void ptp_comm_deinit(struct PtpRuntime *r) {
	if (!r->comm_priv) return;
	ptp_device_close(r);
	CoUninitialize();
	free(r->comm_priv);
	r->comm_priv = NULL;
}

int ptp_device_close(struct PtpRuntime *r) {
	struct PtpCommPriv *priv = r->comm_priv;
	if (!priv) return 0;
	HRESULT hr = 0;
	if (priv->pDevice != NULL) hr = priv->pDevice->Close();
	if (priv->pDevice) { priv->pDevice->Release(); priv->pDevice = NULL; }
	if (priv->pDevValues) { priv->pDevValues->Release(); priv->pDevValues = NULL; }
	if (priv->spResults) { priv->spResults->Release(); priv->spResults = NULL; }
	if (priv->pClientInformation) { priv->pClientInformation->Release(); priv->pClientInformation = NULL; }
	free(priv->device_path); priv->device_path = NULL;
	r->io_kill_switch = 1;
	r->operation_kill_switch = 1;

	if (FAILED(hr)) {
		ptp_error_log(r, "Failed to close the device\n");
	}

	return FAILED(hr);
}

int ptpusb_get_status(struct PtpRuntime *r) {
	struct PtpCommPriv *priv = r->comm_priv;
	if (priv == NULL) return PTP_IO_ERR;
	HANDLE h = CreateFileW(
		priv->device_path,
		GENERIC_READ | GENERIC_WRITE,
		FILE_SHARE_READ | FILE_SHARE_WRITE,
		NULL,
		OPEN_EXISTING,
		0,
		NULL
	);
	if (h == INVALID_HANDLE_VALUE) return -1;
	CloseHandle(h);
	return 0;
}

int ptp_device_reset(struct PtpRuntime *r) {
	return 0;
}

struct PtpDeviceList *ptpusb_device_list(struct PtpRuntime *r) {
	if (ptp_comm_init(r)) return NULL;
	//struct PtpCommPriv *priv = (struct PtpCommPriv *)r->comm_priv;
	ptp_mutex_lock(r);

	IPortableDeviceManager *pPortableDeviceManager = nullptr;

	HRESULT hr = CoCreateInstance(CLSID_PortableDeviceManager, NULL, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&pPortableDeviceManager));
	if (FAILED(hr)) {
		ptp_error_log(r, "CoCreateInstance Error %X\n", HRESULT_FROM_WIN32(GetLastError()));
		ptp_mutex_unlock(r);
		return NULL;
	}

	DWORD mNumDevices;
	hr = pPortableDeviceManager->GetDevices(NULL, &mNumDevices);
	if (FAILED(hr)) {
		ptp_error_log(r, "Error getting devices length\n");
		pPortableDeviceManager->Release();
		ptp_mutex_unlock(r);
		return NULL;
	}

	ptp_error_log(r, "Detected %d devices.\n", mNumDevices);
	if (mNumDevices == 0) {
		pPortableDeviceManager->Release();
		ptp_mutex_unlock(r);
		return (struct PtpDeviceList *)calloc(1, sizeof(struct PtpDeviceList));
	}

	wchar_t **deviceIDs = (wchar_t **)calloc(mNumDevices, sizeof(wchar_t *));
	if (!deviceIDs) { pPortableDeviceManager->Release(); ptp_mutex_unlock(r); return NULL; }

	hr = pPortableDeviceManager->GetDevices(deviceIDs, &mNumDevices);
	if (FAILED(hr)) {
		ptp_error_log(r, "Error getting devices\n");
		free(deviceIDs);
		pPortableDeviceManager->Release();
		ptp_mutex_unlock(r);
		return NULL;
	}

	struct PtpDeviceList *ptplist = (struct PtpDeviceList *)calloc(1, sizeof(struct PtpDeviceList) + (sizeof(struct PtpDeviceEntry) * mNumDevices));
	if (!ptplist) {
		for (unsigned int i = 0; i < mNumDevices; i++) CoTaskMemFree(deviceIDs[i]);
		free(deviceIDs); pPortableDeviceManager->Release(); ptp_mutex_unlock(r); return NULL;
	}
	for (unsigned int i = 0; i < mNumDevices; i++) {
		struct LibWPDDescriptor d = {};
		int rc = wpd_parse_io_path(deviceIDs[i], &d);
		if (rc) {
			ptp_error_log(r, "wpd_parse_io_path");
			continue;
		}

		struct PtpDeviceEntry *entry = &ptplist->devices[ptplist->n_devices];
		ptplist->n_devices++;
		entry->product_id = d.product_id;
		entry->vendor_id = d.vendor_id;
		entry->device_handle_ptr = _wcsdup(deviceIDs[i]);
		if (!entry->device_handle_ptr) ptplist->n_devices--;
	}

	for (unsigned int i = 0; i < mNumDevices; i++) {
		CoTaskMemFree(deviceIDs[i]);
	}
	free(deviceIDs);
	pPortableDeviceManager->Release();

	ptp_mutex_unlock(r);
	return ptplist;
}

int ptp_device_open(struct PtpRuntime *r, struct PtpDeviceEntry *entry) {
	if (!entry || !entry->device_handle_ptr || ptp_comm_init(r)) return PTP_OPEN_FAIL;

	ptp_mutex_lock(r);
	struct PtpCommPriv *priv = r->comm_priv;
	LPCWSTR wszPnPDeviceID = (const wchar_t *)entry->device_handle_ptr;
	IPortableDeviceValues *&pClientInformation = priv->pClientInformation;
	IPortableDeviceContent *content = NULL;
	IPortableDeviceProperties *properties = NULL;
	IPortableDeviceValues *values = NULL;
	ULONG type = 0;
	HRESULT hr = S_OK;
	int rc = PTP_OPEN_FAIL;
	if (priv->pDevice) {
		ptp_mutex_unlock(r);
		return rc;
	}
	priv->device_path = _wcsdup(wszPnPDeviceID);
	if (!priv->device_path) goto done;

	hr = CoCreateInstance(
		CLSID_PortableDeviceValues,
		NULL,
		CLSCTX_INPROC_SERVER,
		IID_IPortableDeviceValues,
		(VOID**)&pClientInformation
	);
	if (FAILED(hr)) goto fail;

	if (FAILED(hr = pClientInformation->SetStringValue(WPD_CLIENT_NAME, L"libpict"))) goto fail;
	if (FAILED(hr = pClientInformation->SetUnsignedIntegerValue(WPD_CLIENT_MAJOR_VERSION, CLIENT_MAJOR_VER))) goto fail;
	if (FAILED(hr = pClientInformation->SetUnsignedIntegerValue(WPD_CLIENT_MINOR_VERSION, CLIENT_MINOR_VER))) goto fail;
	if (FAILED(hr = pClientInformation->SetUnsignedIntegerValue(WPD_CLIENT_REVISION, CLIENT_REVISION))) goto fail;
	if (FAILED(hr = pClientInformation->SetUnsignedIntegerValue(WPD_CLIENT_SECURITY_QUALITY_OF_SERVICE, SECURITY_IMPERSONATION))) goto fail;

	hr = CoCreateInstance(
		CLSID_PortableDeviceFTM,
		NULL,
		CLSCTX_INPROC_SERVER,
		IID_IPortableDevice,
		(VOID**)&priv->pDevice
	);
	if (FAILED(hr)) goto fail;

	hr = priv->pDevice->Open(wszPnPDeviceID, pClientInformation);
	if (hr == E_ACCESSDENIED) {
		// Attempt to open for read-only access
		if (FAILED(hr = pClientInformation->SetUnsignedIntegerValue(WPD_CLIENT_DESIRED_ACCESS, GENERIC_READ))) goto fail;
		hr = priv->pDevice->Open(wszPnPDeviceID, pClientInformation);
	}

	if (FAILED(hr)) goto fail;
	hr = priv->pDevice->Content(&content);
	if (FAILED(hr)) goto fail;
	hr = content->Properties(&properties);
	if (FAILED(hr)) goto fail;
	hr = properties->GetValues(WPD_DEVICE_OBJECT_ID, NULL, &values);
	if (FAILED(hr)) goto fail;
	hr = values->GetUnsignedIntegerValue(WPD_DEVICE_TYPE, &type);
	if (FAILED(hr)) goto fail;

	// WPD_DEVICE_TYPE_GENERIC could be an unrecognized camera
	if (type == WPD_DEVICE_TYPE_CAMERA || type == WPD_DEVICE_TYPE_GENERIC) {
		r->io_kill_switch = 0;
		r->operation_kill_switch = 0;
		rc = 0;
	} else {
		ptp_verbose_log(r, "Device is not a camera! (%d)\n", type);
	}

	goto done;
fail:
	ptp_verbose_log(r, "Failed to open WPD device (%08lx)\n", (unsigned long)hr);
done:
	if (values) values->Release();
	if (properties) properties->Release();
	if (content) content->Release();
	if (rc) ptp_device_close(r);
	ptp_mutex_unlock(r);
	return rc;
}

int ptp_device_connect(struct PtpRuntime *r) {
	if (!r->io_kill_switch) return PTP_IO_ERR;
	struct PtpDeviceList *list = ptpusb_device_list(r);
	if (!list) return PTP_IO_ERR;
	int rc = PTP_NO_DEVICE;
	for (unsigned int i = 0; i < list->n_devices; i++) {
		rc = ptp_device_open(r, &list->devices[i]);
		if (!rc) break;
	}
	ptpusb_free_device_list(list);
	return rc;
}

int ptp_read_int(struct PtpRuntime *r, void *to, unsigned int length) { return 0; }
int ptp_cmd_write(struct PtpRuntime *r, void *to, unsigned int length) { return PTP_IO_ERR; }
int ptp_cmd_read(struct PtpRuntime *r, void *to, unsigned int length) { return PTP_IO_ERR; }

void ptpusb_free_device_list(struct PtpDeviceList *list) {
	for (unsigned int i = 0; i < list->n_devices; i++) {
		free(list->devices[i].device_handle_ptr);
	}
	free(list);
}

static int wpd_prep_command(struct PtpRuntime *r, PROPERTYKEY type, struct PtpCommand *cmd) {
	struct PtpCommPriv *priv = r->comm_priv;
	if (priv->pDevValues) priv->pDevValues->Release();
	priv->pDevValues = nullptr;
	HRESULT hr = CoCreateInstance(
		CLSID_PortableDeviceValues,
		nullptr,
		CLSCTX_INPROC_SERVER,
		IID_PPV_ARGS(&priv->pDevValues)
	);
	if (FAILED(hr)) return hr;

	hr |= priv->pDevValues->SetGuidValue(WPD_PROPERTY_COMMON_COMMAND_CATEGORY, type.fmtid);
	hr |= priv->pDevValues->SetUnsignedIntegerValue(WPD_PROPERTY_COMMON_COMMAND_ID, type.pid);
	hr |= priv->pDevValues->SetUnsignedIntegerValue(WPD_PROPERTY_MTP_EXT_OPERATION_CODE, (ULONG)cmd->code);
	if (hr) {
		ptp_error_log(r, "Error setting command info\n");
		return hr;
	}

	IPortableDevicePropVariantCollection *spMtpParams = nullptr;
	hr = CoCreateInstance(
		CLSID_PortableDevicePropVariantCollection,
		NULL,
		CLSCTX_INPROC_SERVER,
		IID_PPV_ARGS(&spMtpParams)
	);
	if (hr) {
		ptp_error_log(r, "Error creating prop variant collection\n");
		return hr;
	}

	for (unsigned int i = 0; i < cmd->param_length; i++) {
		PROPVARIANT param = { };
		param.vt = VT_UI4;
		param.ulVal = cmd->params[i];
		hr = spMtpParams->Add(&param);
		if (FAILED(hr)) { spMtpParams->Release(); return hr; }
	}

	hr = priv->pDevValues->SetIPortableDevicePropVariantCollectionValue(WPD_PROPERTY_MTP_EXT_OPERATION_PARAMS, spMtpParams);
	if (FAILED(hr)) {
		ptp_error_log(r, "Error setting parameters\n");
		spMtpParams->Release();
		return hr;
	}

	spMtpParams->Release();

	return 0;
}

// Send the required "completion" command
static HRESULT wpd_send_command(struct PtpCommPriv *priv) {
	if (priv->spResults) priv->spResults->Release();
	priv->spResults = NULL;
	HRESULT hr = priv->pDevice->SendCommand(0, priv->pDevValues, &priv->spResults);
	HRESULT status = S_OK;
	if (SUCCEEDED(hr)) hr = priv->spResults->GetErrorValue(WPD_PROPERTY_COMMON_HRESULT, &status);
	return FAILED(hr) ? hr : status;
}

static int send_finished_command(struct PtpRuntime *r, struct PtpCommand *cmd, wchar_t *pwszContext) {
	struct PtpCommPriv *priv = r->comm_priv;
	priv->pDevValues->Clear();

	HRESULT hr = priv->pDevValues->SetGuidValue(WPD_PROPERTY_COMMON_COMMAND_CATEGORY, WPD_COMMAND_MTP_EXT_END_DATA_TRANSFER.fmtid);
	hr |= priv->pDevValues->SetUnsignedIntegerValue(WPD_PROPERTY_COMMON_COMMAND_ID, WPD_COMMAND_MTP_EXT_END_DATA_TRANSFER.pid);
	hr |= priv->pDevValues->SetStringValue(WPD_PROPERTY_MTP_EXT_TRANSFER_CONTEXT, pwszContext);

	if (SUCCEEDED(hr)) hr = wpd_send_command(priv);
	if (FAILED(hr)) {
		ptp_error_log(r, "Failed to send the completion command\n");
		return -1;
	}

	IPortableDevicePropVariantCollection *params = NULL;
	cmd->param_length = 0;
	hr = priv->spResults->GetIPortableDevicePropVariantCollectionValue(WPD_PROPERTY_MTP_EXT_RESPONSE_PARAMS, &params);
	if (FAILED(hr)) {
		ptp_verbose_log(r, "No response params\n");
	} else {
		DWORD params_count = 0;
		params->GetCount(&params_count);

		PROPVARIANT prop;
		cmd->param_length = (int)params_count;
		for (DWORD i = 0; i < params_count; i++) {
			if (i >= 5) break;
			if (FAILED(params->GetAt(i, &prop))) { params->Release(); return -1; }
			cmd->params[i] = prop.ulVal;
			PropVariantClear(&prop);
		}
		if (cmd->param_length > 5) cmd->param_length = 5;
		params->Release();
	}

	DWORD dwResponseCode = 0;
	hr = priv->spResults->GetUnsignedIntegerValue(WPD_PROPERTY_MTP_EXT_RESPONSE_CODE, &dwResponseCode);
	if (FAILED(hr)) {
		ptp_error_log(r, "Failed to get response code %X\n", hr);
		return -1;
	}
	ptp_verbose_log(r, "Return code: 0x%x\n", dwResponseCode);
	cmd->code = (int)dwResponseCode;
	return 0;
}

static int wpd_get_data_size(struct PtpRuntime *r, uint32_t *size) {
	struct PtpCommPriv *priv = r->comm_priv;
	ULONGLONG total = 0;
	HRESULT hr = priv->spResults->GetUnsignedLargeIntegerValue(WPD_PROPERTY_MTP_EXT_TRANSFER_TOTAL_DATA_SIZE, &total);
	if (FAILED(hr) || (total != 0xffffffffULL && total > INT_MAX)) return -1;
	*size = (uint32_t)total;
	return 0;
}

// "If the device reports unknown datasize (0xFFFFFFFF), the driver should call ReadData repeatedly until a short chunk is received"
static int wpd_receive_do_data(struct PtpRuntime *r, struct PtpCommand *cmd, uint32_t expected) {
	struct PtpCommPriv *priv = r->comm_priv;
	wchar_t *pwszContext = NULL;
	uint32_t total = 0;
	bool unknown = expected == 0xffffffffu;
	ULONG chunk = 0;
	int rc = -1;
	HRESULT hr = priv->spResults->GetStringValue(WPD_PROPERTY_MTP_EXT_TRANSFER_CONTEXT, &pwszContext);
	if (FAILED(hr)) return -1;
	if (unknown) {
		if (FAILED(priv->spResults->GetUnsignedIntegerValue(WPD_PROPERTY_MTP_EXT_OPTIMAL_TRANSFER_BUFFER_SIZE, &chunk)) || !chunk)
			chunk = PTP_DEFAULT_SIZE;
	}
	while (unknown || total < expected) {
		ULONG request = unknown ? chunk : expected - total;
		if ((uint64_t)total + request > INT_MAX || ptp_buffer_resize(r, (size_t)total + request + 44)) goto done;
		uint8_t *buffer = r->data + 12 + total;
		hr = priv->pDevValues->Clear();
		hr |= priv->pDevValues->SetGuidValue(WPD_PROPERTY_COMMON_COMMAND_CATEGORY, WPD_COMMAND_MTP_EXT_READ_DATA.fmtid);
		hr |= priv->pDevValues->SetUnsignedIntegerValue(WPD_PROPERTY_COMMON_COMMAND_ID, WPD_COMMAND_MTP_EXT_READ_DATA.pid);
		hr |= priv->pDevValues->SetStringValue(WPD_PROPERTY_MTP_EXT_TRANSFER_CONTEXT, pwszContext);
		hr |= priv->pDevValues->SetUnsignedIntegerValue(WPD_PROPERTY_MTP_EXT_TRANSFER_NUM_BYTES_TO_READ, request);
		hr |= priv->pDevValues->SetBufferValue(WPD_PROPERTY_MTP_EXT_TRANSFER_DATA, buffer, request);
		if (FAILED(hr) || FAILED(wpd_send_command(priv))) goto done;

		BYTE *bufferOut = NULL;
		ULONG cbBytesRead = 0;
		hr = priv->spResults->GetBufferValue(WPD_PROPERTY_MTP_EXT_TRANSFER_DATA, &bufferOut, &cbBytesRead);
		if (FAILED(hr) || cbBytesRead > request) { CoTaskMemFree(bufferOut); goto done; }
		if (cbBytesRead) memcpy(buffer, bufferOut, cbBytesRead);
		CoTaskMemFree(bufferOut);
		total += cbBytesRead;
		if (!cbBytesRead || (unknown && cbBytesRead < request)) break;
	}
	if (!send_finished_command(r, cmd, pwszContext) && (unknown || total == expected)) rc = total;
done:
	CoTaskMemFree(pwszContext);
	return rc;
}

extern "C" int ptpusb_send_packet(struct PtpRuntime *r, unsigned int length) {
	if (r->io_kill_switch || length < 12) return PTP_IO_ERR;
	struct PtpCommPriv *priv = r->comm_priv;
	if (priv == NULL) return PTP_IO_ERR;

	struct PtpBulkContainer *bulk = (struct PtpBulkContainer *)(r->data);
	uint32_t transaction = bulk->transaction;
	uint16_t command_code = bulk->code;
	if (bulk->type == PTP_PACKET_TYPE_COMMAND && (bulk->code == PTP_OC_OpenSession || bulk->code == PTP_OC_CloseSession)) {
		// Fake OpenSession responses since Windows owns the session
		bulk->length = 12;
		bulk->type = PTP_PACKET_TYPE_RESPONSE;
		bulk->code = PTP_RC_OK;
		bulk->transaction = transaction;
		r->data_filled_length = 12;
		return length;
	}

	struct PtpCommand cmd;
	cmd.code = bulk->code;
	cmd.param_length = bulk->type == PTP_PACKET_TYPE_COMMAND ? (length - 12) / 4 : 0;
	if (cmd.param_length > 5) return PTP_IO_ERR;
	for (unsigned int i = 0; i < cmd.param_length; i++) {
		cmd.params[i] = bulk->params[i];
	}

	if (bulk->type == PTP_PACKET_TYPE_COMMAND) {	
		if (r->data_phase_length) {
			HRESULT hr = wpd_prep_command(r, WPD_COMMAND_MTP_EXT_EXECUTE_COMMAND_WITH_DATA_TO_WRITE, &cmd);
			if (FAILED(hr)) {
				ptp_error_log(r, "Failed to prep command\n");
				return -1;
			}

			hr = priv->pDevValues->SetUnsignedLargeIntegerValue(WPD_PROPERTY_MTP_EXT_TRANSFER_TOTAL_DATA_SIZE, r->data_phase_length);
			if (FAILED(hr)) {
				ptp_error_log(r, "Failed to set data size\n");
				return -1;
			}

			hr = wpd_send_command(priv);
			if (FAILED(hr)) {
				ptp_error_log(r, "Failed to send command\n");
				return -1;
			}
		
			r->data_phase_length = 0;
		} else {
			HRESULT hr = wpd_prep_command(r, WPD_COMMAND_MTP_EXT_EXECUTE_COMMAND_WITH_DATA_TO_READ, &cmd);
			if (FAILED(hr)) {
				ptp_error_log(r, "Failed to prep command\n");
				return -1;
			}
			hr = wpd_send_command(priv);
			if (FAILED(hr)) {
				ptp_error_log(r, "Failed to send command\n");
				return -1;
			}

			uint32_t payload_size;
			if (wpd_get_data_size(r, &payload_size)) return PTP_IO_ERR;

			// Receive the PTP response
			int received = wpd_receive_do_data(r, &cmd, payload_size);
			if (received < 0) return PTP_IO_ERR;
			payload_size = received;

			// Place data packet and cmd packet in the out buffer
			struct PtpBulkContainer *out_cmd = (struct PtpBulkContainer *)(r->data);
			out_cmd->length = 12 + payload_size;
			out_cmd->type = PTP_PACKET_TYPE_DATA;
			out_cmd->code = command_code;
			out_cmd->transaction = transaction;

			// Place the response packet 12 bytes
			struct PtpBulkContainer *resp = (struct PtpBulkContainer *)(r->data + out_cmd->length);
			resp->length = 12 + cmd.param_length * 4;
			resp->type = PTP_PACKET_TYPE_RESPONSE;
			resp->code = cmd.code;
			resp->transaction = transaction;
			for (unsigned int i = 0; i < cmd.param_length; i++) resp->params[i] = cmd.params[i];
			r->data_filled_length = out_cmd->length + resp->length;
		}

		return length;
	} else if (bulk->type == PTP_PACKET_TYPE_DATA) {
		wchar_t *pwszContext = NULL;
		if (!priv->spResults || FAILED(priv->spResults->GetStringValue(WPD_PROPERTY_MTP_EXT_TRANSFER_CONTEXT, &pwszContext))) return PTP_IO_ERR;

		HRESULT hr = priv->pDevValues->Clear();
		hr |= priv->pDevValues->SetGuidValue(WPD_PROPERTY_COMMON_COMMAND_CATEGORY, WPD_COMMAND_MTP_EXT_WRITE_DATA.fmtid);
		hr |= priv->pDevValues->SetUnsignedIntegerValue(WPD_PROPERTY_COMMON_COMMAND_ID, WPD_COMMAND_MTP_EXT_WRITE_DATA.pid);
		hr |= priv->pDevValues->SetStringValue(WPD_PROPERTY_MTP_EXT_TRANSFER_CONTEXT, pwszContext);
		hr |= priv->pDevValues->SetUnsignedIntegerValue(WPD_PROPERTY_MTP_EXT_TRANSFER_NUM_BYTES_TO_WRITE, length - 12);
		hr |= priv->pDevValues->SetBufferValue(WPD_PROPERTY_MTP_EXT_TRANSFER_DATA, r->data + 12, length - 12);
		if (SUCCEEDED(hr)) hr = wpd_send_command(priv);
		DWORD cbBytesWritten = 0;
		if (SUCCEEDED(hr)) hr = priv->spResults->GetUnsignedIntegerValue(WPD_PROPERTY_MTP_EXT_TRANSFER_NUM_BYTES_WRITTEN, &cbBytesWritten);
		if (SUCCEEDED(hr) && send_finished_command(r, &cmd, pwszContext)) hr = E_FAIL;
		CoTaskMemFree(pwszContext);
		if (FAILED(hr) || cbBytesWritten != length - 12) return PTP_IO_ERR;

		r->data_phase_length = 0;
		bulk->length = 12 + cmd.param_length * 4;
		bulk->type = PTP_PACKET_TYPE_RESPONSE;
		bulk->code = cmd.code;
		bulk->transaction = transaction;
		for (unsigned int i = 0; i < cmd.param_length; i++) bulk->params[i] = cmd.params[i];
		r->data_filled_length = bulk->length;
		return length;
	} else {
		return PTP_IO_ERR;
	}

	return 0;
}

extern "C" int ptpusb_read_all_packets(struct PtpRuntime *r) {
	// ptpusb_send_packet handles everything
	return 0;
}
