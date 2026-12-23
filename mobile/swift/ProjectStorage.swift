import Foundation
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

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

    // Foundation reports file-open failures differently on Darwin and Linux.
    // lstat distinguishes a missing directory entry from an unreadable file
    // or a dangling symlink; only ENOENT may unlock a new project.
    private static func isMissingPath(_ url: URL) -> Bool {
        url.withUnsafeFileSystemRepresentation { path in
            guard let path else { return false }
            var info=stat()
            return lstat(path,&info) == -1 && errno == ENOENT
        }
    }

    func load(into session: StudioSession) -> LoadResult {
        do {
            guard session.open(try Self.readBounded(url)) else {
                blocked=true;return .protected
            }
            session.markSaved();blocked=false;return .loaded
        } catch {
            if Self.isMissingPath(url) {
                blocked=false;return .missing
            }
            blocked=true;return .protected
        }
    }

    func save(_ session: StudioSession) -> Bool {
        guard !blocked else { return false }
        do {
            try session.save().write(to:url,options:.atomic)
            session.markSaved()
            return true
        } catch { return false }
    }
}
