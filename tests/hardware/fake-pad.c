// SPDX-License-Identifier: GPL-2.0-only
/*
 * A touchpad that does not exist, to try drivers/touchpad without the real one: a bus with one thing in it that speaks HID over I2C and
 * calls by pulling a pin down, on something that says it is AMD's. It counts how often its interrupt is answered: with ours, never.
 * echo 20 >/sys/module/fake_pad/parameters/touch: a finger moves the pointer 20 times, one dot each.
 */
#include <linux/acpi.h>
#include <linux/delay.h>
#include <linux/gpio/driver.h>
#include <linux/i2c.h>
#include <linux/irq.h>
#include <linux/module.h>
#include <linux/platform_device.h>
#include <linux/pm_runtime.h>

static int touch, woken, answered;
module_param(touch, int, 0644);		/* reports still to be read */
module_param(woken, int, 0444);		/* times it was started from the beginning */
module_param(answered, int, 0444);	/* times its interrupt was served */

static bool reset;
static int irq;
static struct i2c_client *pad;
static struct platform_device *home;

static const u8 report[] = {		/* a mouse with X and Y */
	0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x09, 0x01, 0xa1, 0x00, 0x05, 0x09, 0x19, 0x01, 0x29, 0x03, 0x15, 0x00, 0x25, 0x01, 0x95, 0x03,
	0x75, 0x01, 0x81, 0x02, 0x95, 0x01, 0x75, 0x05, 0x81, 0x01, 0x05, 0x01, 0x09, 0x30, 0x09, 0x31, 0x15, 0x81, 0x25, 0x7f, 0x75, 0x08,
	0x95, 0x02, 0x81, 0x06, 0xc0, 0xc0,
};
static const u8 dot[] = { 5, 0, 0, 1, 0 };
static const __le16 about[] = {
	cpu_to_le16(30), cpu_to_le16(0x0100), cpu_to_le16(sizeof(report)), cpu_to_le16(0x21), cpu_to_le16(0x24), cpu_to_le16(5), cpu_to_le16(0x25),
	cpu_to_le16(0), cpu_to_le16(0x22), cpu_to_le16(0x23), cpu_to_le16(0x093a), cpu_to_le16(0x3014), cpu_to_le16(1), 0, 0,
};

static int talk(struct i2c_adapter *bus, struct i2c_msg *m, int n)
{
	int i, reg = -1;

	for (i = 0; i < n; i++) {
		if (!(m[i].flags & I2C_M_RD)) {
			reg = m[i].len >= 2 ? m[i].buf[0] | m[i].buf[1] << 8 : -1;
			if (reg == 0x22 && m[i].len >= 4 && (m[i].buf[3] & 0xf) == 1) {
				reset = true;
				woken++;
			}
			continue;
		}
		memset(m[i].buf, 0, m[i].len);
		if (reg == 0x20) {
			memcpy(m[i].buf, about, min_t(int, m[i].len, sizeof(about)));
		} else if (reg == 0x21) {
			memcpy(m[i].buf, report, min_t(int, m[i].len, sizeof(report)));
		} else if (reset) {
			reset = false;
		} else if (touch > 0 && m[i].len >= 5) {
			memcpy(m[i].buf, dot, sizeof(dot));
			touch--;
		}
	}
	return n;
}
static u32 speaks(struct i2c_adapter *bus) { return I2C_FUNC_I2C | I2C_FUNC_SMBUS_EMUL; }
static const struct i2c_algorithm way = { .xfer = talk, .functionality = speaks };
static struct i2c_adapter bus = { .owner = THIS_MODULE, .algo = &way, .name = "fake-pad" };

static int level(struct gpio_chip *chip, unsigned int pin) { return !(reset || touch > 0); }
static struct gpio_chip pins = { .get = level };
static void nothing(struct irq_data *d) { }
static void served(struct irq_data *d) { answered++; }
static struct irq_chip chip = { .name = "amd_gpio", .irq_mask = nothing, .irq_unmask = served };

/* echo 1 >nap: it goes to sleep and comes back, as when the whole computer does. The machines of the tests cannot */
static int nap(const char *value, const struct kernel_param *param)
{
	const struct dev_pm_ops *pm;
	int ret = -ENODEV;

	device_lock(&pad->dev);
	pm = pad->dev.driver ? pad->dev.driver->pm : NULL;
	if (pm) {
		ret = pm->suspend(&pad->dev);
		touch += 3;		/* while asleep nobody reads it */
		msleep(300);
		if (!ret && touch != 3)
			ret = -EIO;
		touch = 0;
		if (!ret)
			ret = pm->resume(&pad->dev);
	}
	device_unlock(&pad->dev);
	return ret;
}
module_param_call(nap, nap, NULL, NULL, 0200);

static int __init start(void)
{
	struct acpi_device *it = acpi_dev_get_first_match_dev("ASUP1303", NULL, -1);
	struct i2c_board_info info = { .type = "ASUP1303:00", .addr = 0x15, .dev_name = "ASUP1303:00" };

	if (!it)
		return -ENODEV;
	irq = irq_alloc_desc(NUMA_NO_NODE);
	if (irq < 0)
		return irq;
	irq_set_chip_data(irq, &pins);
	irq_set_chip_and_handler(irq, &chip, handle_level_irq);
	irq_modify_status(irq, IRQ_NOREQUEST, IRQ_LEVEL);
	irqd_set_trigger_type(irq_get_irq_data(irq), IRQ_TYPE_LEVEL_LOW);
	home = platform_device_register_simple("fake-pad", -1, NULL, 0);
	bus.dev.parent = &home->dev;
	pm_runtime_enable(&home->dev);
	if (i2c_add_adapter(&bus))
		return -EIO;
	info.irq = irq;
	info.fwnode = acpi_fwnode_handle(it);
	pad = i2c_new_client_device(&bus, &info);
	return PTR_ERR_OR_ZERO(pad);
}
module_init(start);
MODULE_DESCRIPTION("A made-up touchpad");
MODULE_LICENSE("GPL");
