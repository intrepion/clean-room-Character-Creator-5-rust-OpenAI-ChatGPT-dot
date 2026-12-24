import SwiftUI
import MetalKit
import UniformTypeIdentifiers

@main
struct FormwrightApp: App {
    var body: some Scene {
        WindowGroup { StudioView() }
    }
}

private struct StudioView: UIViewControllerRepresentable {
    func makeUIViewController(context: Context) -> StudioController { StudioController() }
    func updateUIViewController(_ controller: StudioController, context: Context) {}
}

private final class StudioController: UIViewController, UIDocumentPickerDelegate {
    private struct Field {
        let name: String
        let kind: UInt32
        let index: UInt32
    }
    private let session = StudioSession()
    private var renderer: MetalStudioRenderer?
    private let surface = MTKView(frame:.zero,device:nil)
    private let status = UILabel()
    private let selector = UIButton(type:.system)
    private let value = UILabel()
    private lazy var precision: UIButton=button("Coarse","precision") { [weak self] in
        guard let self else { return }
        session.toggleFine()
        var config=precision.configuration
        config?.title=session.fineMode ? "Fine" : "Coarse"
        precision.configuration=config
        precision.accessibilityValue=session.fineMode ? "Fine, one unit" : "Coarse, fifty units"
    }
    private lazy var projection: UIButton=button("Persp","projection") { [weak self] in
        guard let self else { return }
        session.toggleProjection()
        var config=projection.configuration
        config?.title=session.orthographic ? "Ortho" : "Persp"
        projection.configuration=config
        projection.accessibilityValue=session.orthographic ? "Orthographic" : "Perspective"
        surface.setNeedsDisplay()
    }
    private lazy var lighting: UIButton=button("Studio","studio-light") { [weak self] in
        guard let self else { return }
        session.cycleLight()
        let name=["Studio","Soft","Rake"][session.studioLight]
        var config=lighting.configuration
        config?.title=name
        lighting.configuration=config
        lighting.accessibilityValue=["Studio","Soft","Raking"][session.studioLight]
        surface.setNeedsDisplay()
    }
    private var selected = 0
    private lazy var storage = ProjectStorage(url:projectURL)
    private var exportFolder: URL?
    private enum ImportKind { case project, pose, body, face, expression }
    private var importKind=ImportKind.project
    private var projectURL: URL {
        FileManager.default.urls(for:.documentDirectory,in:.userDomainMask)[0].appendingPathComponent("character.formwright")
    }
    private let fields: [Field] = ["Height","Shoulder width","Waist width","Hip width","Head width","Jaw width",
         "Nose width","Eye spacing","Brow height","Chin depth","Body mass","Leg length",
         "Nose projection","Mouth width","Ear projection","Eye opening","Smile / frown","Lip fullness","Arm length","Chest depth","Jaw opening","Lid closure","Neck width","Upper arm girth","Thigh girth"].enumerated()
        .map { Field(name:$0.element,kind:0,index:UInt32($0.offset)) }
       + ["Skin","Eyes","Hair style","Outfit","Hair color","Top color","Bottom color"].enumerated()
        .map { Field(name:$0.element,kind:1,index:UInt32($0.offset)) }
      + ["Head yaw","Left arm raise","Right arm raise","Left elbow bend","Right elbow bend",
         "Spine yaw","Left hip flex","Right hip flex","Left knee bend","Right knee bend",
         "Left wrist flex","Right wrist flex","Left ankle flex","Right ankle flex","Spine bend",
         "Left finger curl","Right finger curl","Left thumb curl","Right thumb curl","Eye yaw","Eye pitch","Left forearm twist","Right forearm twist","Left hip spread","Right hip spread","Head pitch","Head roll"].enumerated()
        .map { Field(name:$0.element,kind:2,index:UInt32($0.offset)) }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = UIColor(red:0.143,green:0.168,blue:0.209,alpha:1)
        let loaded=storage.load(into:session)
        renderer=MetalStudioRenderer(view:surface,session:session)
        surface.accessibilityIdentifier="studio-viewport"
        let pan=UIPanGestureRecognizer(target:self,action:#selector(orbit(_:)))
        pan.maximumNumberOfTouches=1
        surface.addGestureRecognizer(pan)
        surface.addGestureRecognizer(UIPinchGestureRecognizer(target:self,action:#selector(zoom(_:))))

        selector.showsMenuAsPrimaryAction=true
        selector.accessibilityIdentifier="field-selector"
        value.textColor = .white
        value.textAlignment = .center
        value.font = .preferredFont(forTextStyle:.body)
        value.adjustsFontForContentSizeCategory=true
        status.textColor = .white
        status.font = .preferredFont(forTextStyle:.footnote)
        status.numberOfLines=2
        status.adjustsFontForContentSizeCategory=true
        let presets=UIStackView(arrangedSubviews:["Base","Tall","Broad","Compact"].enumerated().map { index,title in
            button(title,"proportion-preset-\(index)") { [weak self] in
                if let self { changed(session.preset(UInt32(index))) }
            }
        })
        var facePresetConfig=UIButton.Configuration.tinted()
        facePresetConfig.title="Face…"
        let facePresets=UIButton(configuration:facePresetConfig)
        facePresets.accessibilityIdentifier="face-presets"
        facePresets.accessibilityLabel="Face starting shapes"
        facePresets.menu=UIMenu(title:"Face starting shapes",children:
            ["Neutral face","Soft","Angular","Narrow"].enumerated().map { index,title in
                UIAction(title:title) { [weak self] _ in
                    if let self { changed(session.facePreset(UInt32(index))) }
                }
            } + [UIAction(title:"Copy face shape from project…") { [weak self] _ in self?.pickProject(kind:.face) }])
        facePresets.showsMenuAsPrimaryAction=true
        presets.addArrangedSubview(facePresets)
        let bodyPresets=button("Body…","body-presets") {}
        bodyPresets.accessibilityLabel="Body starting shapes, preserve face"
        bodyPresets.menu=UIMenu(title:"Body starting shapes",children:
            ["Balanced body","Longline body","Broad body","Compact body"].enumerated().map { index,title in
                UIAction(title:title) { [weak self] _ in
                    if let self { changed(session.bodyPreset(UInt32(index))) }
                }
            } + [UIAction(title:"Copy body shape from project…") { [weak self] _ in self?.pickProject(kind:.body) }])
        bodyPresets.showsMenuAsPrimaryAction=true
        presets.addArrangedSubview(bodyPresets)
        presets.distribution = .fillEqually
        let framing=UIStackView(arrangedSubviews:[
            button("Body","frame-body") { [weak self] in if let self { session.frameFace(false); refresh() } },
            button("Face","frame-face") { [weak self] in if let self { session.frameFace(true); refresh() } },
            button("L hand","frame-left-hand") { [weak self] in if let self { session.frameHand(true); refresh() } },
            button("R hand","frame-right-hand") { [weak self] in if let self { session.frameHand(false); refresh() } },
            button("L foot","frame-left-foot") { [weak self] in if let self { session.frameFoot(true); refresh() } },
            button("R foot","frame-right-foot") { [weak self] in if let self { session.frameFoot(false); refresh() } },
            button("Legs","frame-lower-body") { [weak self] in if let self { session.frameLowerBody(); refresh() } }
        ])
        framing.distribution = .fillEqually
        (framing.arrangedSubviews[0] as? UIButton)?.accessibilityLabel="Full body"
        (framing.arrangedSubviews[2] as? UIButton)?.accessibilityLabel="Left hand"
        (framing.arrangedSubviews[3] as? UIButton)?.accessibilityLabel="Right hand"
        (framing.arrangedSubviews[4] as? UIButton)?.accessibilityLabel="Left foot"
        (framing.arrangedSubviews[5] as? UIButton)?.accessibilityLabel="Right foot"
        (framing.arrangedSubviews[6] as? UIButton)?.accessibilityLabel="Lower body"
        let valueRow=UIStackView(arrangedSubviews:[value,precision,projection,lighting])
        valueRow.distribution = .fill
        precision.widthAnchor.constraint(equalTo:projection.widthAnchor).isActive=true
        value.widthAnchor.constraint(equalTo:projection.widthAnchor,multiplier:2).isActive=true
        projection.accessibilityLabel="Camera projection"
        projection.accessibilityValue="Perspective"
        lighting.widthAnchor.constraint(equalTo:projection.widthAnchor).isActive=true
        lighting.accessibilityLabel="Studio lighting"
        lighting.accessibilityValue="Studio"
        precision.accessibilityLabel="Adjustment precision"
        precision.accessibilityValue="Coarse, fifty units"
        let posePresets=button("Pose…","pose-presets") {}
        posePresets.accessibilityLabel="Pose starting points"
        posePresets.menu=UIMenu(title:"Pose starting points",children:
            ["Neutral pose","Relaxed pose","Open arms","Step pose"].enumerated().map { index,title in
                UIAction(title:title) { [weak self] _ in
                    if let self { changed(session.posePreset(UInt32(index))) }
                }
            } + [UIAction(title:"Copy pose from project…") { [weak self] _ in self?.pickProject(kind:.pose) }])
        posePresets.showsMenuAsPrimaryAction=true
        let expressionPresets=button("Expr…","expression-presets") {}
        expressionPresets.accessibilityLabel="Expression starting points"
        expressionPresets.menu=UIMenu(title:"Expression starting points",children:
            ["Neutral expression","Gentle smile","Open mouth","Blink"].enumerated().map { index,title in
                UIAction(title:title) { [weak self] _ in
                    if let self { changed(session.expressionPreset(UInt32(index))) }
                }
            } + [UIAction(title:"Copy expression from project…") { [weak self] _ in self?.pickProject(kind:.expression) }])
        expressionPresets.showsMenuAsPrimaryAction=true
        let poseTools=UIStackView(arrangedSubviews:[posePresets,expressionPresets,
            button("Mirror pose","mirror-pose") { [weak self] in if let self { changed(session.poseTool(0)) } },
            button("Reset pose","reset-pose") { [weak self] in if let self { changed(session.poseTool(1)) } }
        ])
        poseTools.distribution = .fillEqually
        let angles=button("Angle","view-angle") {}
        angles.accessibilityLabel="View angle"
        angles.showsMenuAsPrimaryAction=true
        angles.menu=UIMenu(children:ViewAngle.allCases.map { angle in
            UIAction(title:angle.title) { [weak self] _ in
                if let self { session.orient(angle); surface.setNeedsDisplay() }
            }
        })
        let comparison=UIStackView(arrangedSubviews:[
            button("Set reference","mark-reference") { [weak self] in if let self { referenceChanged(session.markReference()) } },
            button("Compare / current","compare") { [weak self] in if let self { referenceChanged(session.toggleComparison()) } },
            angles
        ])
        comparison.distribution = .fillEqually
        let toolbar=UIStackView(arrangedSubviews:[
            button("−","decrement") { [weak self] in self?.change(-1) },
            button("+","increment") { [weak self] in self?.change(1) },
            button("Zero","reset-field") { [weak self] in self?.resetSelected() },
            button("Undo","undo") { [weak self] in if let self { changed(session.undo()) } },
            button("Redo","redo") { [weak self] in if let self { changed(session.redo()) } }
        ])
        toolbar.distribution = .fillEqually
        let files=UIStackView(arrangedSubviews:[
            button("Save","save") { [weak self] in self?.save() },
            button("Open","open") { [weak self] in self?.requestOpen() },
            button("Copy","copy-project") { [weak self] in self?.export(0) },
            button("GLB","export-glb") { [weak self] in self?.export(1) },
            button("Rigged","export-rigged") { [weak self] in self?.export(2) }
        ])
        files.distribution = .fillEqually
        let advancedExports=UIStackView(arrangedSubviews:[
            button("Expression","export-expression") { [weak self] in self?.export(5) },
            button("Shape cage","export-cage") { [weak self] in self?.requestCageExport() },
            button("Rig sizes","rig-sizes") { [weak self] in self?.showRigSizes() }
        ])
        advancedExports.distribution = .fillEqually
        let stack=UIStackView(arrangedSubviews:[surface,framing,selector,valueRow,presets,poseTools,comparison,toolbar,files,advancedExports,status])
        stack.axis = .vertical
        stack.spacing=4
        stack.translatesAutoresizingMaskIntoConstraints=false
        view.addSubview(stack)
        let guide=view.safeAreaLayoutGuide
        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo:guide.topAnchor),
            stack.leadingAnchor.constraint(equalTo:guide.leadingAnchor,constant:8),
            stack.trailingAnchor.constraint(equalTo:guide.trailingAnchor,constant:-8),
            stack.bottomAnchor.constraint(equalTo:guide.bottomAnchor),
            surface.heightAnchor.constraint(greaterThanOrEqualToConstant:90)
        ])
        report(loaded == .protected ? "Saved project could not be opened; existing file protected." :
            renderer == nil ? "Metal viewport unavailable" : "Ready")
        refresh()
    }
    private func button(_ title:String,_ id:String,_ action:@escaping @MainActor ()->Void)->UIButton {
        var config=UIButton.Configuration.tinted()
        config.title=title
        let button=UIButton(configuration:config)
        button.accessibilityIdentifier=id
        button.addAction(UIAction { _ in action() },for:.touchUpInside)
        return button
    }
    private var menuSelection: Int?
    private lazy var fieldGroups:[(String,[Int])]=[
        ("Body",fields.indices.filter { fields[$0].kind==0 && session.morphRegion(fields[$0].index)==0 }),
        ("Face",fields.indices.filter { fields[$0].kind==0 && session.morphRegion(fields[$0].index)==1 }),
        ("Appearance",fields.indices.filter { fields[$0].kind==1 }),
        ("Head & torso",fields.indices.filter { fields[$0].kind==2 && session.jointRegion(fields[$0].index)==0 }),
        ("Arms & hands",fields.indices.filter { fields[$0].kind==2 && session.jointRegion(fields[$0].index)==1 }),
        ("Legs & feet",fields.indices.filter { fields[$0].kind==2 && session.jointRegion(fields[$0].index)==2 })
    ]
    private func refresh(render:Bool=true) {
        selector.setTitle(fields[selected].name,for:.normal)
        if menuSelection != selected {
            menuSelection=selected
            selector.menu=UIMenu(children:fieldGroups.map { title,range in
                UIMenu(title:title,children:range.map { i in
                    UIAction(title:fields[i].name,state:i==selected ? .on : .off) { [weak self] _ in
                        self?.selected=i;self?.refresh(render:false)
                    }
                })
            })
        }
        let field=fields[selected]
        value.text=(session.isComparing() ? "Reference view • " : "")+"\(field.name): \(session.text(field.kind,field.index))"
        if render { surface.setNeedsDisplay() }
    }
    private func resetSelected() {
        let field=fields[selected]; changed(session.set(field.kind,field.index,0))
    }
    private func change(_ direction:Int32) {
        let field=fields[selected]
        let result=session.adjust(field.kind,field.index,direction)
        if result < 0 { report("Value is at its limit.") } else { changed(result) }
    }
    private func referenceChanged(_ result:Int32) {
        if result==1 { refresh() }
    }
    private func showRigSizes() {
        let d=session.rigDimensions()
        let alert=UIAlertController(title:"Rest rig dimensions",message:"Working character, joint-to-joint mm (not tailoring sizes).\nShoulders: \(d[0])\nHips: \(d[1])\nArm: \(d[2])\nLeg: \(d[3])",preferredStyle:.alert)
        alert.addAction(UIAlertAction(title:"Close",style:.cancel))
        present(alert,animated:true)
    }
    private func report(_ message:String) {
        status.text=(session.hasUnsavedEdits() ? "Unsaved edits" : "No unsaved edits")+" • "+message
    }
    private func changed(_ result:Int32) {
        if result==1 { report("Project updated");refresh() }
    }
    @objc private func orbit(_ gesture:UIPanGestureRecognizer) {
        let delta=gesture.translation(in:surface)
        session.orbit(horizontal:Float(delta.x)*0.009,vertical:Float(delta.y)*0.009)
        gesture.setTranslation(.zero,in:surface)
        surface.setNeedsDisplay()
    }
    @objc private func zoom(_ gesture:UIPinchGestureRecognizer) {
        session.zoom(factor:Float(gesture.scale))
        gesture.scale=1
        surface.setNeedsDisplay()
    }
    private func save() {
        guard !storage.blocked else {
            report("Existing file protected; copy your current project instead.");return
        }
        if storage.save(session) {
            report("Saved on this device")
        } else { report("Save failed; previous file preserved") }
    }
    private func requestOpen() {
        if !session.hasUnsavedEdits() { pickProject();return }
        let alert=UIAlertController(title:"Open project?",message:"Unsaved edits will be replaced only if a valid project opens.",preferredStyle:.alert)
        alert.addAction(UIAlertAction(title:"Cancel",style:.cancel))
        alert.addAction(UIAlertAction(title:"Open",style:.destructive) { [weak self] _ in self?.pickProject() })
        present(alert,animated:true)
    }
    private func pickProject(kind:ImportKind = .project) {
        importKind=kind
        let picker=UIDocumentPickerViewController(forOpeningContentTypes:[.data],asCopy:true)
        picker.delegate=self
        present(picker,animated:true)
    }
    private func requestCageExport() {
        let field=fields[selected]
        guard field.kind==0 else { report("Select a body or face shape field first");return }
        let alert=UIAlertController(title:"Export shape cage",message:"Export minimum and maximum targets for \(field.name)? This unposed rest mesh has no clothing, eyes, hair or rig. Your character remains unchanged.",preferredStyle:.alert)
        alert.addAction(UIAlertAction(title:"Cancel",style:.cancel))
        alert.addAction(UIAlertAction(title:"Export",style:.default) { [weak self] _ in
            guard let self else { return }
            guard let bytes=session.exportCage(field.index) else { report("Export failed");return }
            exportBytes(bytes,name:"character-shape-\(field.index+1).cage.glb")
        })
        present(alert,animated:true)
    }
    private func export(_ kind:UInt32) {
        guard let bytes=session.export(kind) else { report("Export failed");return }
        let name=kind==0 ? "character.formwright" : kind==1 ? "character.glb" : kind==5 ? "character-expression.glb" : "character-rigged.glb"
        exportBytes(bytes,name:name)
    }
    private func exportBytes(_ bytes:Data,name:String) {
        let folder=FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString,isDirectory:true)
        do {
            try FileManager.default.createDirectory(at:folder,withIntermediateDirectories:false)
            let url=folder.appendingPathComponent(name)
            try bytes.write(to:url,options:.atomic)
            exportFolder=folder
            let picker=UIDocumentPickerViewController(forExporting:[url],asCopy:true)
            picker.delegate=self
            present(picker,animated:true)
        } catch { try? FileManager.default.removeItem(at:folder);report("Export failed") }
    }
    func documentPickerWasCancelled(_ controller:UIDocumentPickerViewController) { importKind = .project;clearExport() }
    func documentPicker(_ controller:UIDocumentPickerViewController,didPickDocumentsAt urls:[URL]) {
        if exportFolder != nil { clearExport();report("Exported file");return }
        let kind=importKind;importKind = .project
        guard let url=urls.first else { return }
        let scoped=url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        do {
            let bytes=try ProjectStorage.readBounded(url)
            if kind == .project {
                guard session.open(bytes) else { report("Invalid project; current edits preserved");return }
                report("Project opened");refresh()
            } else {
                let label:String
                let result:Int32
                switch kind {
                case .pose: label="Pose";result=session.copyPose(bytes)
                case .body: label="Body shape";result=session.copyShape(bytes,0)
                case .face: label="Face shape";result=session.copyShape(bytes,1)
                case .expression: label="Expression";result=session.copyExpression(bytes)
                case .project: return
                }
                switch result {
                case 1: report(label+" copied");refresh()
                case 0: report(label+" already matches")
                default: report("Invalid copy source; current edits preserved")
                }
            }
        } catch { report(kind == .project ? "Open failed; current edits preserved" : "Copy failed; current edits preserved") }
    }
    private func clearExport() {
        if let folder=exportFolder { try? FileManager.default.removeItem(at:folder);exportFolder=nil }
    }
}
