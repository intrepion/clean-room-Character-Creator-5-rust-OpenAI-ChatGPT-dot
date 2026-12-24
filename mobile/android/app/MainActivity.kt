package org.formwright

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.os.Bundle
import android.os.Build
import android.view.WindowInsets
import java.io.InputStream
import android.util.AtomicFile
import android.view.View
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.LinearLayout
import android.widget.PopupMenu
import android.widget.Spinner
import android.widget.TextView
import java.io.File

class MainActivity : Activity() {
    private lateinit var session: StudioSession
    private lateinit var surface: StudioSurface
    private lateinit var value: TextView
    private lateinit var status: TextView
    private lateinit var file: AtomicFile
    private var selected = 0
    private var pendingKind = 0
    private var pendingCageIndex = -1
    private var blockedSave = false
    private var closeCallback: android.window.OnBackInvokedCallback? = null

    private data class Field(val name: String,val kind: Int,val index: Int)
    private val fields =
        listOf("Height","Shoulder width","Waist width","Hip width","Head width","Jaw width",
            "Nose width","Eye spacing","Brow height","Chin depth","Body mass","Leg length",
            "Nose projection","Mouth width","Ear projection","Eye opening","Smile / frown","Lip fullness","Arm length","Chest depth","Jaw opening","Lid closure","Neck width","Upper arm girth","Thigh girth")
            .mapIndexed { i,n -> Field(n,0,i) } +
        listOf("Skin","Eyes","Hair style","Outfit","Hair color","Top color","Bottom color").mapIndexed { i,n -> Field(n,1,i) } +
        listOf("Head yaw","Left arm raise","Right arm raise","Left elbow bend","Right elbow bend",
            "Spine yaw","Left hip flex","Right hip flex","Left knee bend","Right knee bend",
            "Left wrist flex","Right wrist flex","Left ankle flex","Right ankle flex","Spine bend",
            "Left finger curl","Right finger curl","Left thumb curl","Right thumb curl","Eye yaw","Eye pitch","Left forearm twist","Right forearm twist","Left hip spread","Right hip spread","Head pitch","Head roll")
            .mapIndexed { i,n -> Field(n,2,i) }

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        session=StudioSession()
        file=AtomicFile(File(filesDir,"character.formwright"))
        val read = runCatching { file.openRead().use(::readBounded) }
        val disk=read.getOrNull()
        val diskInvalid=disk != null && !session.open(disk)
        if(disk != null && !diskInvalid) session.markSaved()
        val restored=state?.getByteArray("snapshot")
        val restoreFailed=restored != null && !session.open(restored)
        state?.getByteArray("savedBaseline")?.let(session::restoreSavedBaseline)
        val readFailed=read.isFailure && (file.baseFile.exists() || File(file.baseFile.path+".bak").exists())
        blockedSave=diskInvalid || restoreFailed || readFailed || (state?.getBoolean("blockedSave") ?: false)
        pendingKind=state?.getInt("pendingKind") ?: 0
        pendingCageIndex=state?.getInt("pendingCageIndex",-1) ?: -1
        val root=LinearLayout(this).apply { orientation=LinearLayout.VERTICAL }
        root.setOnApplyWindowInsetsListener { view,insets ->
            if(Build.VERSION.SDK_INT>=30) {
                val bars=insets.getInsets(WindowInsets.Type.systemBars())
                view.setPadding(bars.left,bars.top,bars.right,bars.bottom)
            } else {
                @Suppress("DEPRECATION")
                view.setPadding(insets.systemWindowInsetLeft,insets.systemWindowInsetTop,
                    insets.systemWindowInsetRight,insets.systemWindowInsetBottom)
            }
            insets
        }
        surface=StudioSurface(this,session)
        root.addView(surface, LinearLayout.LayoutParams(-1,0,1f))
        val selector=Spinner(this).apply { contentDescription="Editing field" }
        val category=Spinner(this).apply { contentDescription="Editing category" }
        category.adapter=ArrayAdapter(this,android.R.layout.simple_spinner_dropdown_item,listOf("All","Body","Face","Appearance","Pose","Head & torso","Arms & hands","Legs & feet"))
        val categories=fields.map { f ->
            when(f.kind) {
                0 -> session.morphRegion(f.index)+1
                1 -> 3
                else -> session.jointRegion(f.index)+5
            }
        }
        var visibleFields=fields.indices.toList()
        selector.adapter=ArrayAdapter(this,android.R.layout.simple_spinner_dropdown_item,visibleFields.map { fields[it].name })
        val selectorRow=LinearLayout(this).apply { orientation=LinearLayout.HORIZONTAL }
        selectorRow.addView(category,LinearLayout.LayoutParams(0,-2,1f))
        selectorRow.addView(selector,LinearLayout.LayoutParams(0,-2,2f))
        root.addView(selectorRow)
        value=TextView(this); status=TextView(this)
        val valueRow=LinearLayout(this).apply { orientation=LinearLayout.HORIZONTAL }
        valueRow.addView(value,LinearLayout.LayoutParams(0,-2,2f))
        val precision=Button(this).apply {
            text="Coarse"
            contentDescription="Adjustment precision: coarse, fifty units"
            setOnClickListener {
                session.toggleFine()
                text=if(session.fineMode) "Fine" else "Coarse"
                contentDescription=if(session.fineMode) "Adjustment precision: fine, one unit" else "Adjustment precision: coarse, fifty units"
            }
        }
        valueRow.addView(precision,LinearLayout.LayoutParams(0,-2,1f))
        val projection=Button(this).apply {
            text="Persp"
            contentDescription="Camera projection: perspective"
            setOnClickListener {
                session.toggleProjection()
                text=if(session.orthographic) "Ortho" else "Persp"
                contentDescription=if(session.orthographic) "Camera projection: orthographic" else "Camera projection: perspective"
                surface.refresh()
            }
        }
        valueRow.addView(projection,LinearLayout.LayoutParams(0,-2,1f))
        val lighting=Button(this).apply {
            text="Studio"
            contentDescription="Studio lighting: studio"
            setOnClickListener {
                session.cycleLight()
                text=listOf("Studio","Soft","Rake")[session.studioLight]
                contentDescription="Studio lighting: "+listOf("studio","soft","raking")[session.studioLight]
                surface.refresh()
            }
        }
        valueRow.addView(lighting,LinearLayout.LayoutParams(0,-2,1f))
        root.addView(valueRow)
        fun row(vararg controls: Pair<String,()->Unit>):List<Button> {
            val line=LinearLayout(this).apply { orientation=LinearLayout.HORIZONTAL }
            val buttons=controls.map { (title,action) -> Button(this).apply {
                text=title; setOnClickListener { action() }
                line.addView(this, LinearLayout.LayoutParams(0,-2,1f))
            } }
            root.addView(line)
            return buttons
        }
        val presets=row("Base" to { changed(session.preset(0)) }, "Tall" to { changed(session.preset(1)) },
            "Broad" to { changed(session.preset(2)) }, "Compact" to { changed(session.preset(3)) },
            "Face…" to {}, "Body…" to {})
        presets[4].contentDescription="Face starting shapes"
        presets[4].setOnClickListener { anchor ->
            PopupMenu(this,anchor).apply {
                listOf("Neutral face","Soft","Angular","Narrow").forEachIndexed { i,title ->
                    menu.add(0,i,i,title)
                }
                menu.add(0,4,4,"Copy face shape from project…")
                setOnMenuItemClickListener { item ->
                    if(item.itemId==4) pickProject(kind=9) else changed(session.facePreset(item.itemId))
                    true
                }
                show()
            }
        }
        presets[5].contentDescription="Body starting shapes, preserve face"
        presets[5].setOnClickListener { anchor ->
            PopupMenu(this,anchor).apply {
                listOf("Balanced body","Longline body","Broad body","Compact body").forEachIndexed { i,title ->
                    menu.add(0,i,i,title)
                }
                menu.add(0,4,4,"Copy body shape from project…")
                setOnMenuItemClickListener { item ->
                    if(item.itemId==4) pickProject(kind=8) else changed(session.bodyPreset(item.itemId))
                    true
                }
                show()
            }
        }
        val framing=row("Body" to { session.frameFace(false); surface.refresh() },
            "Face" to { session.frameFace(true); surface.refresh() },
            "L hand" to { session.frameHand(true); surface.refresh() },
            "R hand" to { session.frameHand(false); surface.refresh() },
            "L foot" to { session.frameFoot(true); surface.refresh() },
            "R foot" to { session.frameFoot(false); surface.refresh() },
            "Legs" to { session.frameLowerBody(); surface.refresh() })
        framing[0].contentDescription="Full body"
        framing[2].contentDescription="Left hand"
        framing[3].contentDescription="Right hand"
        framing[4].contentDescription="Left foot"
        framing[5].contentDescription="Right foot"
        framing[6].contentDescription="Lower body"
        val poseTools=row("Pose…" to {}, "Mirror pose" to { changed(session.poseTool(0)) }, "Reset pose" to { changed(session.poseTool(1)) }, "Expr…" to {})
        poseTools[0].contentDescription="Pose starting points"
        poseTools[0].setOnClickListener { anchor ->
            PopupMenu(this,anchor).apply {
                listOf("Neutral pose","Relaxed pose","Open arms","Step pose").forEachIndexed { i,title -> menu.add(0,i,i,title) }
                menu.add(0,4,4,"Copy pose from project…")
                setOnMenuItemClickListener { item ->
                    if(item.itemId==4) pickProject(kind=7) else changed(session.posePreset(item.itemId))
                    true
                }
                show()
            }
        }
        poseTools[3].contentDescription="Expression starting points"
        poseTools[3].setOnClickListener { anchor ->
            PopupMenu(this,anchor).apply {
                listOf("Neutral expression","Gentle smile","Open mouth","Blink").forEachIndexed { i,title -> menu.add(0,i,i,title) }
                menu.add(0,4,4,"Copy expression from project…")
                setOnMenuItemClickListener { item ->
                    if(item.itemId==4) pickProject(kind=10) else changed(session.expressionPreset(item.itemId))
                    true
                }
                show()
            }
        }
        val comparison=row("Set reference" to { referenceChanged(session.markReference()) }, "Compare / current" to { referenceChanged(session.toggleComparison()) }, "Angle" to {})
        comparison[2].contentDescription="View angle"
        comparison[2].setOnClickListener { anchor ->
            PopupMenu(this,anchor).apply {
                ViewAngle.entries.forEach { angle -> menu.add(0,angle.ordinal,angle.ordinal,angle.title) }
                setOnMenuItemClickListener { item ->
                    val angle=ViewAngle.entries.getOrNull(item.itemId) ?: return@setOnMenuItemClickListener false
                    session.orient(angle); surface.refresh(); true
                }
                show()
            }
        }
        row("−" to { change(-1) }, "+" to { change(1) }, "Zero" to { resetSelected() },
            "Undo" to { changed(session.undo()) }, "Redo" to { changed(session.redo()) })
        row("Save" to { save() },"GLB" to { export(1) },"Rigged GLB" to { export(2) })
        row("Expression rig" to { export(5) }, "Shape cage" to { requestCageExport() }, "Rig sizes" to { showRigSizes() })
        row("Open project" to { requestOpen() },"Copy project" to { export(3) })
        root.addView(status)
        selector.onItemSelectedListener=object:AdapterView.OnItemSelectedListener{
            override fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long) {
                visibleFields.getOrNull(position)?.let { selected=it; redraw(render=false) }
            }
            override fun onNothingSelected(parent: AdapterView<*>?) {}
        }
        category.onItemSelectedListener=object:AdapterView.OnItemSelectedListener{
            override fun onItemSelected(parent:AdapterView<*>?,view:View?,position:Int,id:Long) {
                val next=fields.indices.filter { i -> position==0 || categories[i]==position || (position==4 && fields[i].kind==2) }
                if(next==visibleFields)return
                val target=if(selected in next)selected else next.first()
                visibleFields=next
                selector.adapter=ArrayAdapter(this@MainActivity,android.R.layout.simple_spinner_dropdown_item,next.map { fields[it].name })
                selector.setSelection(next.indexOf(target))
                selected=target
                redraw(render=false)
            }
            override fun onNothingSelected(parent:AdapterView<*>?) {}
        }
        setContentView(root)
        root.requestApplyInsets()
        if(Build.VERSION.SDK_INT>=33) {
            closeCallback=android.window.OnBackInvokedCallback { requestClose() }
            onBackInvokedDispatcher.registerOnBackInvokedCallback(
                android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT,closeCallback!!)
        }
        redraw()
        if(blockedSave) report("Saved project could not be opened; existing file is protected.") else report("Ready")
    }
    private fun readBounded(input: InputStream): ByteArray {
        val buffer=ByteArray(4096)
        var used=0
        while(used<buffer.size) {
            val n=input.read(buffer,used,buffer.size-used)
            if(n<=0) break
            used+=n
        }
        return buffer.copyOf(used)
    }
    private fun resetSelected() {
        val f=fields[selected]; changed(session.set(f.kind,f.index,0))
    }
    private fun change(delta: Int) {
        val f=fields[selected]
        val result=session.adjust(f.kind,f.index,delta)
        if(result<0) report("Value is at its limit.") else changed(result)
    }
    private fun referenceChanged(result: Int) {
        if(result==1) redraw()
    }
    private fun showRigSizes() {
        val d=session.rigDimensions()
        AlertDialog.Builder(this).setTitle("Rest rig dimensions")
            .setMessage("Working character, joint-to-joint mm (not tailoring sizes).\nShoulders: ${d[0]}\nHips: ${d[1]}\nArm: ${d[2]}\nLeg: ${d[3]}")
            .setPositiveButton("Close",null).show()
    }
    private fun report(message: String) {
        status.text=(if(session.hasUnsavedEdits()) "Unsaved edits" else "No unsaved edits")+" • "+message
    }
    private fun changed(result: Int) {
        if(result==1) { report("Project updated");redraw() }
    }
    private fun redraw(render:Boolean=true) {
        val f=fields[selected]
        value.text=(if(session.isComparing()) "Reference view • " else "")+"${f.name}: ${session.text(f.kind,f.index)}"
        if(render)surface.refresh()
    }
    private fun save(): Boolean {
        if(blockedSave) { report("Existing project protected; export your current character instead.");return false }
        return runCatching {
            val stream=file.startWrite()
            try { stream.write(session.save());file.finishWrite(stream) }
            catch(e: Exception) { file.failWrite(stream);throw e }
        }.fold(
            onSuccess={session.markSaved();report("Saved on this device");true},
            onFailure={report("Save failed; existing file preserved");false}
        )
    }
    private fun requestCageExport() {
        val field=fields[selected]
        if(field.kind!=0) { report("Select a body or face shape field first");return }
        AlertDialog.Builder(this)
            .setMessage("Export minimum and maximum targets for ${field.name}? This unposed rest mesh has no clothing, eyes, hair or rig. Your character remains unchanged.")
            .setPositiveButton("Export") { _,_-> export(6,field.index) }
            .setNeutralButton("Cancel",null).show()
    }
    @Suppress("DEPRECATION")
    private fun export(kind: Int,cageIndex: Int = -1) {
        pendingKind=kind
        pendingCageIndex=cageIndex
        val intent=Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type=if(kind==3) "application/octet-stream" else "model/gltf-binary"
            putExtra(Intent.EXTRA_TITLE,when(kind) { 1->"character.glb";2->"character-rigged.glb";5->"character-expression.glb";6->"character-shape-${cageIndex+1}.cage.glb";else->"character.formwright" })
        }
        startActivityForResult(intent,1)
    }
    private fun requestOpen() {
        if(session.hasUnsavedEdits()) AlertDialog.Builder(this).setMessage("Discard unsaved changes if another project opens?")
            .setPositiveButton("Open") { _,_->pickProject() }.setNeutralButton("Cancel",null).show()
        else pickProject()
    }
    @Suppress("DEPRECATION")
    private fun pickProject(kind:Int=4) {
        pendingKind=kind
        pendingCageIndex=-1
        startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE);type="*/*"
        },1)
    }
    @Deprecated("Framework document picker")
    override fun onActivityResult(request: Int,result: Int,data: Intent?) {
        super.onActivityResult(request,result,data)
        if(request!=1) return
        val kind=pendingKind
        val cageIndex=pendingCageIndex
        pendingKind=0
        pendingCageIndex=-1
        val uri=data?.data
        if(result!=RESULT_OK || kind !in 1..10 || uri==null) return
        if(kind==4 || kind in 7..10) {
            val imported=runCatching { checkNotNull(contentResolver.openInputStream(uri)).use(::readBounded) }
                .getOrNull()
            if(kind==4) {
                if(imported!=null && session.open(imported)) { redraw();report("Project opened") }
                else report("Invalid project; current edits preserved")
            } else {
                val label=when(kind) { 7->"Pose";8->"Body shape";9->"Face shape";else->"Expression" }
                val changed=imported?.let { when(kind) {
                    7 -> session.copyPose(it)
                    10 -> session.copyExpression(it)
                    else -> session.copyShape(it,kind-8)
                } }
                when(changed) {
                    1 -> { redraw();report("$label copied") }
                    0 -> report("$label already matches")
                    else -> report("Invalid copy source; current edits preserved")
                }
            }
            return
        }
        runCatching {
            val bytes=checkNotNull(session.documentExport(kind,cageIndex))
            checkNotNull(contentResolver.openOutputStream(uri)).use { it.write(bytes) }
        }
            .onSuccess { report("Exported file") }.onFailure { report("Export failed") }
    }
    override fun onSaveInstanceState(state: Bundle) {
        state.putByteArray("snapshot",session.save())
        state.putByteArray("savedBaseline",session.savedBaseline());state.putBoolean("blockedSave",blockedSave)
        state.putInt("pendingKind",pendingKind);state.putInt("pendingCageIndex",pendingCageIndex)
        super.onSaveInstanceState(state)
    }
    @Deprecated("Framework back navigation")
    override fun onBackPressed() { requestClose() }
    private fun requestClose() {
        if(!session.hasUnsavedEdits()) { finish();return }
        AlertDialog.Builder(this).setMessage("Save changes before closing?")
            .setPositiveButton("Save") { _,_ -> if(save()) finish() }
            .setNegativeButton("Discard") { _,_ -> finish() }
            .setNeutralButton("Cancel",null).show()
    }
    override fun onPause() { surface.onPause();super.onPause() }
    override fun onResume() { super.onResume();surface.onResume();surface.refresh() }
    override fun onDestroy() {
        if(Build.VERSION.SDK_INT>=33) closeCallback?.let { onBackInvokedDispatcher.unregisterOnBackInvokedCallback(it) }
        session.close();super.onDestroy()
    }
}
