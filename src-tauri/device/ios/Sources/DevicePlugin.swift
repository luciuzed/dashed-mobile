import Foundation
import Tauri
import UIKit

private struct ExportArgs: Decodable {
    let path: String
}

final class DevicePlugin: Plugin, UIDocumentPickerDelegate {
    private var exportRequest: Invoke?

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
