import Darwin
import EventKit
import Foundation
import Tauri
import UIKit

private struct AgendaArgs: Decodable {
    let startMs: Int64
    let endMs: Int64
    let request: Bool
}

private struct ExportArgs: Decodable {
    let path: String
}

final class DevicePlugin: Plugin, UIDocumentPickerDelegate {
    private let eventStore = EKEventStore()
    private let calendarQueue = DispatchQueue(label: "app.stilldashboard.calendar")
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

    @objc func agenda(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(AgendaArgs.self)
        if EKEventStore.authorizationStatus(for: .event) == .fullAccess {
            readAgenda(args, invoke)
        } else if args.request {
            eventStore.requestFullAccessToEvents { granted, _ in
                if granted {
                    self.readAgenda(args, invoke)
                } else {
                    self.resolveEmpty(invoke)
                }
            }
        } else {
            resolveEmpty(invoke)
        }
    }

    private func resolveEmpty(_ invoke: Invoke) {
        invoke.resolve(["accessible": false, "sources": [[String: String]](), "events": [[String: String]]()])
    }

    private func readAgenda(_ args: AgendaArgs, _ invoke: Invoke) {
        calendarQueue.async {
            let start = Date(timeIntervalSince1970: Double(args.startMs) / 1000)
            let end = Date(timeIntervalSince1970: Double(args.endMs) / 1000)
            let calendars = self.eventStore.calendars(for: .event)
            let sources = calendars.map { calendar in
                ["id": calendar.calendarIdentifier, "title": calendar.title, "account": calendar.source.title]
            }
            let date = DateFormatter()
            date.calendar = Calendar(identifier: .gregorian)
            date.locale = Locale(identifier: "en_US_POSIX")
            date.timeZone = .autoupdatingCurrent
            date.dateFormat = "yyyy-MM-dd"
            let predicate = self.eventStore.predicateForEvents(withStart: start, end: end, calendars: calendars)
            let events: [[String: Any]] = self.eventStore.events(matching: predicate)
                .filter { $0.status != .canceled }
                .map { item in
                    let startMs = Int64(item.startDate.timeIntervalSince1970 * 1000)
                    var event: [String: Any] = [
                        "id": "\(item.eventIdentifier ?? "event"):\(startMs)",
                        "calendarId": item.calendar.calendarIdentifier,
                        "title": item.title ?? "Untitled event",
                        "startMs": startMs,
                        "endMs": Int64(item.endDate.timeIntervalSince1970 * 1000)
                    ]
                    if item.isAllDay {
                        event["allDayStart"] = date.string(from: item.startDate)
                        event["allDayEnd"] = date.string(from: item.endDate)
                    }
                    return event
                }
            invoke.resolve(["accessible": true, "sources": sources, "events": events])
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

