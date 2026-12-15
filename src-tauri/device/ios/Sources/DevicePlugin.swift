import Darwin
import Foundation
import Tauri
import UIKit

private struct ExportArgs: Decodable {
    let path: String
}

final class DevicePlugin: Plugin, UIDocumentPickerDelegate {
    private let statsQueue = DispatchQueue(label: "app.stilldashboard.stats")
    private var cpuSample: (busy: UInt64, total: UInt64)?
    private var exportRequest: Invoke?

    @objc func systemStats(_ invoke: Invoke) {
        statsQueue.async {
            let host = mach_host_self()
            defer { mach_port_deallocate(mach_task_self_, host) }
            var cpu = host_cpu_load_info()
            var cpuCount = mach_msg_type_number_t(MemoryLayout<host_cpu_load_info>.size / MemoryLayout<integer_t>.size)
            let cpuResult = withUnsafeMutablePointer(to: &cpu) { pointer in
                pointer.withMemoryRebound(to: integer_t.self, capacity: Int(cpuCount)) {
                    host_statistics(host, HOST_CPU_LOAD_INFO, $0, &cpuCount)
                }
            }
            let totalMemory = ProcessInfo.processInfo.physicalMemory
            var memory = vm_statistics64()
            var memoryCount = mach_msg_type_number_t(MemoryLayout<vm_statistics64>.stride / MemoryLayout<integer_t>.stride)
            let memoryResult = withUnsafeMutablePointer(to: &memory) { pointer in
                pointer.withMemoryRebound(to: integer_t.self, capacity: Int(memoryCount)) {
                    host_statistics64(host, HOST_VM_INFO64, $0, &memoryCount)
                }
            }
            let usedPages = UInt64(memory.active_count) + UInt64(memory.wire_count) + UInt64(memory.compressor_page_count)
            let usedMemory = min(totalMemory, usedPages * UInt64(getpagesize()))
            var result: [String: Any] = [
                "cpuLabel": "CPU",
                "ramUsed": usedMemory,
                "ramTotal": memoryResult == KERN_SUCCESS ? totalMemory : 0,
                "ramLabel": "RAM"
            ]
            if cpuResult == KERN_SUCCESS {
                let (user, system, idle, nice) = cpu.cpu_ticks
                let busy = UInt64(user) + UInt64(system) + UInt64(nice)
                let total = busy + UInt64(idle)
                if let previous = self.cpuSample, total > previous.total, busy >= previous.busy {
                    result["cpu"] = min(100, 100 * Double(busy - previous.busy) / Double(total - previous.total))
                }
                self.cpuSample = (busy, total)
            }
            invoke.resolve(result)
        }
    }

    @objc func exportDocument(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(ExportArgs.self)
        DispatchQueue.main.async {
            guard self.exportRequest == nil, let view = self.manager.viewController else {
                invoke.reject("Files is already open or unavailable.")
                return
            }
            let picker = UIDocumentPickerViewController(forExporting: [URL(fileURLWithPath: args.path)], asCopy: true)
            picker.delegate = self
            self.exportRequest = invoke
            view.present(picker, animated: true)
        }
    }

    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        exportRequest?.resolve(!urls.isEmpty)
        exportRequest = nil
    }

    func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) {
        exportRequest?.resolve(false)
        exportRequest = nil
    }
}

@_cdecl("init_plugin_dashed_device")
public func initPlugin() -> Plugin {
    DevicePlugin()
}
