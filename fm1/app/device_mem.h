/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* read first in our own units (sound.c, the core): where the sound engine's big buffers live on the FM-1 */
#pragma once
#ifndef PLAT_HOST
#define SY_BIG __attribute__((section(".pool")))
#define SY_HOT __attribute__((section(".app_ram")))   /* the sound code runs from RAM: from the flash, its cache refetched it every block (97% of the deadline) */
#endif
