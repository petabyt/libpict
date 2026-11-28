/// @file
/// @brief Example of using the device list API
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <libpict.h>

int main(void) {
	struct PtpRuntime *r = ptp_new(PTP_USB);

	struct PtpDeviceList *list = ptpusb_device_list(r);
	if (list == NULL || list->n_devices == 0) {
		printf("No PTP/USB devices found.\n");
		return 0;
	}

	for (unsigned int i = 0; i < list->n_devices; i++) {
		printf("Device #%d:\n", i);
		printf("  product id: %04x\n", list->devices[i].product_id);
		printf("  vendor id: %04x\n", list->devices[i].vendor_id);
		printf("  Vendor friendly name: '%s'\n", list->devices[i].manufacturer);
		printf("  Model friendly name: '%s'\n", list->devices[i].name);
	}

	ptpusb_free_device_list(list);
	ptp_close(r);

	if (ptp_device_connect(r)) {
		printf("Device connection error\n");
		return 1;
	}

	ptp_open_session(r);
	ptp_close_session(r);

	ptp_device_close(r);
	return 0;
}

