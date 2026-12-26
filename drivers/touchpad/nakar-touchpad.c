// SPDX-License-Identifier: GPL-2.0-only
/*
 * The touchpad of the ASUS Vivobook M3504YA (PixArt ASUP1303).
 *
 * It hangs when it is read each time it calls: it stops answering, and not even restarting brings it back. Here nobody answers its call.
 * A timer looks at whether it is calling, which costs one read of a register, and only then asks what it has to say.
 *
 * It is the kernel's own driver, i2c-hid, unchanged and taken from the kernel this is built for; all that changes is who tells it to read.
 * Watching the pin instead of the interrupt is an idea of Coiby Xu ("HID: i2c-hid: add polling mode based on connected GPIO chip's
 * pin status", 2020), proposed for the kernel and never merged.
 *
 * Nothing happens on any other computer: it needs that model and that touchpad, and it is not even loaded if the touchpad is not there.
 * If it cannot start, the kernel's driver takes over.
 */
#include <linux/acpi.h>
#include <linux/dmi.h>
#include <linux/gpio/driver.h>
#include <linux/i2c.h>
#include <linux/interrupt.h>
#include <linux/irq.h>
#include <linux/module.h>
#include <linux/pm_runtime.h>
#include <linux/workqueue.h>

#define QUIET_MS 10			/* how often it looks while nobody touches it */
#define BUSY_MS 4			/* and while a finger is moving */

struct i2c_hid;
static void i2c_hid_get_input(struct i2c_hid *ihid);

/* There is only one in this computer */
static struct {
	struct i2c_hid *ihid;
	unsigned int irq;
	struct gpio_chip *chip;		/* NULL: the pin cannot be read, and the interrupt is used */
	unsigned long pin;
	bool high;			/* it calls with the pin up */
	unsigned long last;		/* when it last said something */
	struct delayed_work look;
} pad;

static void pad_look(struct work_struct *work)
{
	int level = pad.chip->get(pad.chip, pad.pin);

	if (level >= 0 && !!level == pad.high) {
		i2c_hid_get_input(pad.ihid);
		pad.last = jiffies;
	}
	schedule_delayed_work(&pad.look, msecs_to_jiffies(time_before(jiffies, pad.last + HZ / 2) ? BUSY_MS : QUIET_MS));
}

static void pad_on(void)
{
	if (pad.chip)
		schedule_delayed_work(&pad.look, 0);
	else
		enable_irq(pad.irq);
}

static void pad_off(void)
{
	if (pad.chip)
		cancel_delayed_work_sync(&pad.look);
	else
		disable_irq(pad.irq);
}

static int pad_ask(unsigned int irq, irq_handler_t quick, irq_handler_t slow, unsigned long flags, const char *name, void *ihid)
{
	struct irq_data *data = irq_get_irq_data(irq);
	u32 type = irq_get_trigger_type(irq);
	int ret = request_threaded_irq(irq, quick, slow, flags | IRQF_NO_AUTOEN, name, ihid);

	if (ret)
		return ret;
	pad.ihid = ihid;
	pad.irq = irq;
	pad.chip = NULL;
	pad.last = jiffies;
	/* AMD's pins keep their chip there; of the others it is not known */
	if (data && data->chip && data->chip->name && !strcmp(data->chip->name, "amd_gpio")) {
		pad.chip = irq_data_get_irq_chip_data(data);
		pad.pin = irqd_to_hwirq(data);
		pad.high = type & (IRQ_TYPE_LEVEL_HIGH | IRQ_TYPE_EDGE_RISING);
		if (pad.chip && !pad.chip->get)
			pad.chip = NULL;
	}
	pr_info("nakar-touchpad: %s\n", pad.chip ? "watching its pin" : "its pin cannot be read, using the interrupt");
	return 0;
}

static void pad_leave(unsigned int irq, void *ihid)
{
	if (pad.chip)
		cancel_delayed_work_sync(&pad.look);
	free_irq(irq, ihid);
}

/* From here on, the kernel's driver, with those five in the place of its interrupt */
#define request_threaded_irq pad_ask
#define enable_irq(irq) pad_on()
#define disable_irq(irq) pad_off()
#define free_irq pad_leave
#undef EXPORT_SYMBOL_GPL
#define EXPORT_SYMBOL_GPL(name)
#undef module_i2c_driver
#define module_i2c_driver(driver)
#undef MODULE_DEVICE_TABLE
#define MODULE_DEVICE_TABLE(type, name)
#include "i2c-hid-core.c"
#include "i2c-hid-acpi.c"

static const struct dmi_system_id computers[] = {
	{ .matches = { DMI_MATCH(DMI_SYS_VENDOR, "ASUSTeK"), DMI_MATCH(DMI_BOARD_NAME, "M3504YA") } },
	{ }
};

static const struct acpi_device_id pads[] = { { "ASUP1303" }, { } };

/* Asleep, its bus stops waking it */
static int pad_probe(struct i2c_client *client)
{
	struct device *bus = client->adapter->dev.parent;
	int ret = i2c_hid_acpi_probe(client);

	if (!ret) {
		pm_runtime_forbid(&client->dev);
		if (bus)
			pm_runtime_forbid(bus);
	}
	return ret;
}

static void pad_remove(struct i2c_client *client)
{
	struct device *bus = client->adapter->dev.parent;

	if (bus)
		pm_runtime_allow(bus);
	pm_runtime_allow(&client->dev);
	i2c_hid_core_remove(client);
}

/* The kernel's driver may have got there first: it is asked to leave, and gets it back if ours cannot start */
static void pad_take(void)
{
	struct device *dev = bus_find_device_by_name(&i2c_bus_type, NULL, "i2c-ASUP1303:00");

	if (!dev)
		return;
	if (READ_ONCE(dev->driver) != &i2c_hid_acpi_driver.driver) {
		device_release_driver(dev);
		if (device_driver_attach(&i2c_hid_acpi_driver.driver, dev) && device_attach(dev) < 0)
			dev_warn(dev, "left without a driver\n");
	}
	put_device(dev);
}

static int __init pad_start(void)
{
	int ret;

	if (!dmi_check_system(computers))
		return -ENODEV;
	INIT_DELAYED_WORK(&pad.look, pad_look);
	i2c_hid_acpi_driver.driver.name = "nakar-touchpad";
	i2c_hid_acpi_driver.driver.acpi_match_table = pads;
	/* So that by the time it is loaded it is already known who has it */
	i2c_hid_acpi_driver.driver.probe_type = PROBE_FORCE_SYNCHRONOUS;
	i2c_hid_acpi_driver.probe = pad_probe;
	i2c_hid_acpi_driver.remove = pad_remove;
	ret = i2c_add_driver(&i2c_hid_acpi_driver);
	if (!ret)
		pad_take();
	return ret;
}
module_init(pad_start);

static void __exit pad_end(void)
{
	i2c_del_driver(&i2c_hid_acpi_driver);
}
module_exit(pad_end);
