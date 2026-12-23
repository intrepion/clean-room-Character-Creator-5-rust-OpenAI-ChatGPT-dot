import Foundation

/// App-owned local project. Never silently replace an unreadable prior save.
final class ProjectStorage {
    enum LoadResult { case missing, loaded, protected }
    private let url: URL
    private(set) var blocked = false
    init(url: URL) { self.url=url }

    static func readBounded(_ url: URL) throws -> Data {
        let file=try FileHandle(forReadingFrom:url)
        defer { try? file.close() }
        var data=Data()
        while data.count<4096, let part=try file.read(upToCount:4096-data.count),!part.isEmpty {
            data.append(part)
        }
        return data
    }

    func load(into session: StudioSession) -> LoadResult {
        do {
            guard session.open(try Self.readBounded(url)) else {
                blocked=true;return .protected
            }
            blocked=false;return .loaded
        } catch let error as CocoaError where error.code == .fileReadNoSuchFile && !FileManager.default.fileExists(atPath:url.path) {
            blocked=false;return .missing
        } catch {
            blocked=true;return .protected
        }
    }

    func save(_ session: StudioSession) -> Bool {
        guard !blocked else { return false }
        do {
            try session.save().write(to:url,options:.atomic)
            return true
        } catch { return false }
    }
}
