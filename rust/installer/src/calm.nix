# Written by NakarOS: only the everyday graphics card. The NVIDIA one stays off; Settings › Displays can turn it on again
{ ... }: {
  boot.blacklistedKernelModules = [ "nouveau" "nvidia" "nvidia_drm" "nvidia_modeset" "nvidia_uvm" ];
  # Without a driver, the computer cuts its power when it is allowed to
  services.udev.extraRules = ''
    ACTION=="add|bind", SUBSYSTEM=="pci", ATTR{vendor}=="0x10de", TEST=="power/control", ATTR{power/control}="auto"
  '';
}
