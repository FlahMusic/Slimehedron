/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* read first in our own units (sound.c, the core): where the sound engine's big buffers live on the FM-1 */
#pragma once
#ifndef PLAT_HOST
#define SY_BIG __attribute__((section(".pool")))
#endif
