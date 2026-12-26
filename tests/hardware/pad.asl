// A made-up ASUP1303 hanging from the bus QEMU has: nobody answers there, but the system sees it and looks for its driver
DefinitionBlock ("", "SSDT", 2, "NAKAR", "PAD", 1)
{
    External (\_SB.PCI0.SFB, DeviceObj)
    Scope (\_SB.PCI0.SFB)
    {
        Device (PAD0)
        {
            Name (_HID, "ASUP1303")
            Name (_CID, "PNP0C50")
            Name (_UID, 0)
            Name (_CRS, ResourceTemplate () { I2cSerialBusV2 (0x15, ControllerInitiated, 100000, AddressingMode7Bit, "\\_SB.PCI0.SFB", 0, ResourceConsumer) })
            Method (_STA) { Return (0x0F) }
            Method (_DSM, 4)
            {
                If (LEqual (Arg0, ToUUID ("3cdff6f7-4267-4555-ad05-b30a3d8938de")))
                {
                    If (LEqual (Arg2, Zero)) { Return (Buffer () { 0x03 }) }
                    Return (0x20)
                }
                Return (Buffer () { 0x00 })
            }
        }
    }
}
