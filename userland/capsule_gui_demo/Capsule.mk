CAPSULE_SLUG             := gui_demo
CAPSULE_HANDLE           := gui_demo
CAPSULE_DOMAIN           := com.example
CAPSULE_DIR              := userland/capsule_gui_demo
CAPSULE_BIN_NAME         := gui_demo
CAPSULE_NAMESPACE        := com.example.gui_demo
CAPSULE_SERVICE_ENDPOINT := service:4916:com.example.gui_demo
CAPSULE_REPLY_ENDPOINT   := reply:4917:endpoint.com.example.gui_demo.reply
CAPSULE_REQUIRED_CAPS    := 0x1819

CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell input_router net.dns net.sockets policy power vfs_pool wm
CAPSULE_SUMMARY          := Shows the buttons and lists a program can use.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
