package org.formwright
import java.io.File

fun main(args: Array<String>) {
    NativeModel().use { model ->
        check(model.set(0, 0, 350) == 1)
        check(model.set(1, 0, 4) == 1)
        check(model.set(2, 3, 450) == 1)
        check(model.get(2, 3) == 450)
        check(model.undo() == 1 && model.get(2, 3) == 0)
        check(model.redo() == 1 && model.get(2, 3) == 450)
        val snapshot = model.export(0)!!
        NativeModel().use { second ->
            check(second.restore(snapshot))
            check(second.export(0)!!.contentEquals(snapshot))
            check(second.undo() == 0)
            check(!second.restore(byteArrayOf(1, 2, 3)))
            check(!second.restore(ByteArray(100000)))
            check(second.export(0)!!.contentEquals(snapshot))
            check(second.set(0, 0, 1001) == -1)
            check(second.export(4) == null)
        }
        val dir = File(args[0])
        File(dir, "kotlin.formwright").writeBytes(snapshot)
        File(dir, "kotlin.glb").writeBytes(model.export(1)!!)
        File(dir, "kotlin-rigged.glb").writeBytes(model.export(2)!!)
        val preview = model.preview()!!
        check(preview.vertexCount > 20_000 && preview.indexCount > 100_000)
        val packet = ByteArray(preview.data().remaining())
        preview.data().get(packet)
        check(preview.data().isReadOnly)
        check(PreviewPacket.takeOwnership(byteArrayOf(1,2,3)) == null)
        check(PreviewPacket.takeOwnership(packet.copyOf(packet.size - 1)) == null)
        check(PreviewPacket.takeOwnership(packet.copyOf().apply { this[0] = 0 }) == null)
        check(PreviewPacket.takeOwnership(packet.copyOf().apply { this[11] = -1 }) == null)
        File(dir, "kotlin.preview").writeBytes(packet)
        model.close()
        check(runCatching { model.get(0, 0) }.isFailure)
    }
    StudioSession().use { edits ->
        check(!edits.hasUnsavedEdits())
        check(edits.set(0,0,100)==1 && edits.hasUnsavedEdits())
        val editBytes=edits.save()
        check(edits.export(0)!!.contentEquals(editBytes) && edits.hasUnsavedEdits())
        edits.frameFace(true);edits.markReference();edits.toggleComparison()
        check(edits.hasUnsavedEdits())
        check(edits.undo()==1 && !edits.hasUnsavedEdits())
        check(edits.redo()==1 && edits.hasUnsavedEdits())
        edits.markSaved()
        check(!edits.hasUnsavedEdits())
        check(edits.undo()==1 && edits.hasUnsavedEdits())
        check(edits.redo()==1 && !edits.hasUnsavedEdits())
        check(!edits.open(byteArrayOf(1,2,3)) && !edits.hasUnsavedEdits())
        val baseline=edits.savedBaseline()
        baseline[0]=0
        check(!edits.hasUnsavedEdits())
        val original=edits.savedBaseline()
        check(edits.set(0,0,200)==1)
        val working=edits.save()
        StudioSession().use { restored ->
            check(restored.open(working))
            restored.restoreSavedBaseline(original)
            check(restored.hasUnsavedEdits())
            check(restored.open(editBytes) && !restored.hasUnsavedEdits())
        }
    }
    StudioSession().use { fine ->
        val fineNeutral=fine.save()
        check(!fine.fineMode && fine.adjust(0,17,1)==1 && fine.get(0,17)==50)
        val coarse=fine.save();val coarsePacket=fine.preview
        fine.toggleFine()
        check(fine.fineMode && fine.save().contentEquals(coarse) && fine.preview===coarsePacket)
        check(fine.adjust(0,17,1)==1 && fine.text(0,17)=="51")
        val shape=fine.save()
        check(fine.adjust(2,0,-1)==1 && fine.text(2,0)=="-0.1°")
        check(fine.adjust(1,0,1)==1 && fine.text(1,0)=="1")
        val precise=fine.save()
        File(args[0],"kotlin-fine.formwright").writeBytes(precise)
        File(args[0],"kotlin-fine.glb").writeBytes(fine.export(1)!!)
        File(args[0],"kotlin-fine-rigged.glb").writeBytes(fine.export(2)!!)
        val packet=fine.preview.data()
        File(args[0],"kotlin-fine.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(fine.undo()==1 && fine.undo()==1 && fine.save().contentEquals(shape))
        val unchanged=fine.preview
        fine.toggleFine()
        check(!fine.fineMode && fine.preview===unchanged && fine.save().contentEquals(shape))
        check(fine.adjust(99,0,1)==-1 && fine.adjust(0,99,1)==-1 && fine.adjust(0,0,0)==-1)
        check(fine.redo()==1 && fine.redo()==1 && fine.save().contentEquals(precise))
        check(fine.open(precise) && fine.text(2,0)=="-0.1°" && fine.text(0,17)=="51")
        check(fine.set(0,0,1000)==1)
        fine.toggleFine()
        val limit=fine.preview
        check(fine.adjust(0,0,1)==-1 && fine.preview===limit)
        check(fine.open(fineNeutral) && fine.text(99,0)=="—")
        fine.toggleFine()
        check(fine.adjust(2,0,1)==1 && fine.text(2,0)=="5.0°")
        check(fine.adjust(1,0,1)==1 && fine.text(1,0)=="1")
        check(fine.adjust(1,0,-1)==1 && fine.text(1,0)=="0")
    }
    StudioSession().use { arm ->
        val original=arm.save()
        check(arm.set(0,18,1000)==1 && arm.text(0,18)=="1000")
        val saved=arm.save()
        check(saved.size==97 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTA")
        File(args[0],"kotlin-arm.formwright").writeBytes(saved)
        File(args[0],"kotlin-arm.glb").writeBytes(arm.export(1)!!)
        File(args[0],"kotlin-arm-rigged.glb").writeBytes(arm.export(2)!!)
        val packet=arm.preview.data()
        File(args[0],"kotlin-arm.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(arm.open(saved) && arm.get(0,18)==1000)
        check(arm.set(0,18,0)==1 && arm.save().contentEquals(original))
    }
    StudioSession().use { chest ->
        val original=chest.save()
        check(chest.set(0,18,1000)==1)
        val v10=chest.save()
        check(chest.set(0,19,1000)==1 && chest.text(0,19)=="1000")
        val saved=chest.save()
        check(saved.size==99 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTB")
        File(args[0],"kotlin-chest.formwright").writeBytes(saved)
        File(args[0],"kotlin-chest.glb").writeBytes(chest.export(1)!!)
        File(args[0],"kotlin-chest-rigged.glb").writeBytes(chest.export(2)!!)
        val packet=chest.preview.data()
        File(args[0],"kotlin-chest.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(chest.open(saved) && chest.get(0,19)==1000)
        check(chest.set(0,19,0)==1 && chest.save().contentEquals(v10))
        check(chest.set(0,18,0)==1 && chest.save().contentEquals(original))
    }
    StudioSession().use { colors ->
        val original=colors.save()
        check(colors.set(1,5,4)==1 && colors.text(1,5)=="Rust")
        check(colors.set(1,6,2)==1 && colors.text(1,6)=="Ivory")
        val saved=colors.save()
        check(saved.size==101 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTC")
        File(args[0],"kotlin-colors.formwright").writeBytes(saved)
        File(args[0],"kotlin-colors.glb").writeBytes(colors.export(1)!!)
        File(args[0],"kotlin-colors-rigged.glb").writeBytes(colors.export(2)!!)
        val packet=colors.preview.data()
        File(args[0],"kotlin-colors.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(colors.open(saved) && colors.get(1,5)==4 && colors.get(1,6)==2)
        check(colors.set(1,5,0)==1 && colors.set(1,6,0)==1 && colors.save().contentEquals(original))
    }
    StudioSession().use { jaw ->
        val original=jaw.save()
        check(jaw.set(0,20,1000)==1 && jaw.text(0,20)=="1000")
        val saved=jaw.save()
        check(saved.size==103 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTD")
        File(args[0],"kotlin-jaw.formwright").writeBytes(saved)
        File(args[0],"kotlin-jaw.glb").writeBytes(jaw.export(1)!!)
        File(args[0],"kotlin-jaw-rigged.glb").writeBytes(jaw.export(2)!!)
        val packet=jaw.preview.data()
        File(args[0],"kotlin-jaw.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(jaw.open(saved) && jaw.get(0,20)==1000)
        check(jaw.set(0,20,-1000)==1 && jaw.set(0,20,0)==1 && jaw.save().contentEquals(original))
    }
    StudioSession().use { blink ->
        val original=blink.save()
        val openPreview=blink.preview.data()
        check(blink.set(0,21,1000)==1)
        val saved=blink.save()
        check(saved.size==109 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTF")
        val packet=blink.preview.data()
        check(packet!=openPreview)
        File(args[0],"kotlin-blink.formwright").writeBytes(saved)
        File(args[0],"kotlin-blink.glb").writeBytes(blink.export(1)!!)
        File(args[0],"kotlin-blink-rigged.glb").writeBytes(blink.export(2)!!)
        File(args[0],"kotlin-blink-expression.glb").writeBytes(blink.export(5)!!)
        check(blink.save().contentEquals(saved))
        File(args[0],"kotlin-blink.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(blink.open(saved) && blink.get(0,21)==1000)
        check(blink.set(0,21,0)==1 && blink.save().contentEquals(original) && blink.preview.data()==openPreview)
    }
    StudioSession().use { neck ->
        val original=neck.save()
        val originalPreview=neck.preview.data()
        check(neck.set(0,22,1000)==1)
        val saved=neck.save()
        check(saved.size==111 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTG")
        File(args[0],"kotlin-neck.formwright").writeBytes(saved)
        File(args[0],"kotlin-neck.glb").writeBytes(neck.export(1)!!)
        File(args[0],"kotlin-neck-rigged.glb").writeBytes(neck.export(2)!!)
        val packet=neck.preview.data()
        File(args[0],"kotlin-neck.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(neck.open(saved) && neck.get(0,22)==1000)
        check(neck.set(0,22,0)==1 && neck.save().contentEquals(original) && neck.preview.data()==originalPreview)
    }
    StudioSession().use { girth ->
        val original=girth.save()
        val originalPreview=girth.preview.data()
        check(girth.set(0,23,1000)==1)
        val saved=girth.save()
        check(saved.size==113 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTH")
        File(args[0],"kotlin-girth.formwright").writeBytes(saved)
        File(args[0],"kotlin-girth.glb").writeBytes(girth.export(1)!!)
        File(args[0],"kotlin-girth-rigged.glb").writeBytes(girth.export(2)!!)
        val packet=girth.preview.data()
        File(args[0],"kotlin-girth.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(girth.open(saved) && girth.get(0,23)==1000)
        check(girth.set(0,23,0)==1 && girth.save().contentEquals(original) && girth.preview.data()==originalPreview)
    }
    StudioSession().use { twist ->
        val original=twist.save(); val originalPreview=twist.preview.data()
        check(twist.set(2,21,700)==1 && twist.set(2,22,-700)==1)
        val saved=twist.save()
        check(saved.size==117 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTI" && twist.preview.data()!=originalPreview)
        File(args[0],"kotlin-twist.formwright").writeBytes(saved)
        File(args[0],"kotlin-twist.glb").writeBytes(twist.export(1)!!)
        File(args[0],"kotlin-twist-rigged.glb").writeBytes(twist.export(2)!!)
        val packet=twist.preview.data()
        File(args[0],"kotlin-twist.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(twist.open(saved) && twist.get(2,21)==700 && twist.get(2,22)==-700)
        check(twist.poseTool(0)==1 && twist.get(2,21)==-700 && twist.get(2,22)==700)
        check(twist.poseTool(1)==1 && twist.save().contentEquals(original) && twist.preview.data()==originalPreview)
    }
    StudioSession().use { hip ->
        val original=hip.save(); val originalPreview=hip.preview.data()
        check(hip.set(2,23,450)==1 && hip.set(2,24,450)==1)
        val saved=hip.save()
        check(saved.size==121 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTJ" && hip.preview.data()!=originalPreview)
        File(args[0],"kotlin-hip.formwright").writeBytes(saved)
        File(args[0],"kotlin-hip.glb").writeBytes(hip.export(1)!!)
        File(args[0],"kotlin-hip-rigged.glb").writeBytes(hip.export(2)!!)
        val packet=hip.preview.data()
        File(args[0],"kotlin-hip.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(hip.open(saved) && hip.get(2,23)==450 && hip.get(2,24)==450)
        check(hip.set(2,23,-150)==1 && hip.poseTool(0)==1 && hip.get(2,23)==450 && hip.get(2,24)==-150)
        check(hip.poseTool(1)==1 && hip.save().contentEquals(original) && hip.preview.data()==originalPreview)
    }
    StudioSession().use { thigh ->
        val original=thigh.save(); val originalPreview=thigh.preview.data()
        check(thigh.set(0,24,1000)==1)
        val saved=thigh.save()
        check(saved.size==123 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTK" && thigh.preview.data()!=originalPreview)
        File(args[0],"kotlin-thigh.formwright").writeBytes(saved)
        File(args[0],"kotlin-thigh.glb").writeBytes(thigh.export(1)!!)
        File(args[0],"kotlin-thigh-rigged.glb").writeBytes(thigh.export(2)!!)
        val packet=thigh.preview.data()
        File(args[0],"kotlin-thigh.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(thigh.open(saved) && thigh.get(0,24)==1000)
        check(thigh.set(0,24,0)==1 && thigh.save().contentEquals(original) && thigh.preview.data()==originalPreview)
    }
    StudioSession().use { regions ->
        val saved=regions.save()
        val packet=regions.preview
        check((0 until 25).filter { regions.morphRegion(it)==0 }==listOf(0,1,2,3,10,11,18,19,22,23,24))
        check((0 until 25).count { regions.morphRegion(it)==1 }==14)
        check(regions.morphRegion(99)==-1 && regions.save().contentEquals(saved) && regions.preview===packet && regions.undo()==0)
        check((0 until 27).filter { regions.jointRegion(it)==0 }==listOf(0,5,14,19,20,25,26))
        check((0 until 27).filter { regions.jointRegion(it)==1 }==listOf(1,2,3,4,10,11,15,16,17,18,21,22))
        check((0 until 27).filter { regions.jointRegion(it)==2 }==listOf(6,7,8,9,12,13,23,24))
        check(regions.jointRegion(-1)==-1 && regions.save().contentEquals(saved) && regions.preview===packet && regions.undo()==0)
    }
    StudioSession().use { hands ->
        val body=hands.uniforms(384,384)!!
        val project=hands.save()
        val packet=hands.preview
        val glb=hands.export(1)!!
        fun cameraFile(value:FloatArray,name:String) {
            val buffer=java.nio.ByteBuffer.allocate(48).order(java.nio.ByteOrder.LITTLE_ENDIAN)
            value.forEach { buffer.putFloat(it) }
            File(args[0],"kotlin-$name.camera").writeBytes(buffer.array())
        }
        hands.frameHand(true)
        val left=hands.uniforms(384,384)!!
        check(left.size==12 && left[4]==.60f && left[8] < -.35f)
        cameraFile(left,"left-hand")
        hands.frameHand(false)
        val right=hands.uniforms(384,384)!!
        check(right[8]==-left[8] && right[5]==left[5] && right[9]==left[9])
        cameraFile(right,"right-hand")
        check(hands.preview===packet && hands.save().contentEquals(project) && hands.export(1)!!.contentEquals(glb) && hands.undo()==0)
        hands.frameFace(false)
        check(hands.uniforms(384,384)!!.contentEquals(body))
        check(hands.markReference()==0 && hands.set(0,18,1000)==1 && hands.set(2,3,650)==1)
        hands.frameHand(true)
        val posed=hands.uniforms(384,384)!!
        check(kotlin.math.abs(posed[9]-left[9])>.05f)
        cameraFile(posed,"posed-hand")
        val posedProject=hands.save()
        val posedPacket=hands.preview
        File(args[0],"kotlin-posed-hand.formwright").writeBytes(posedProject)
        val preview=posedPacket.data()
        File(args[0],"kotlin-posed-hand.preview").writeBytes(ByteArray(preview.remaining()).also{preview.get(it)})
        File(args[0],"kotlin-posed-hand.glb").writeBytes(hands.export(1)!!)
        File(args[0],"kotlin-posed-hand-rigged.glb").writeBytes(hands.export(2)!!)
        check(hands.toggleComparison()==1 && hands.uniforms(384,384)!!.contentEquals(left))
        val referencePacket=hands.preview.data()
        val originalPacket=packet.data()
        check(referencePacket==originalPacket && hands.save().contentEquals(posedProject))
        check(hands.toggleComparison()==1 && hands.uniforms(384,384)!!.contentEquals(posed))
        check(hands.preview.data()==posedPacket.data())
        hands.orbit(.8f,0f)
        val orbit=hands.uniforms(384,384)!!
        check(orbit[8]==posed[8] && orbit[9]==posed[9] && orbit[0]!=posed[0])
        hands.frameFace(false)
        check(hands.uniforms(384,384)!!.contentEquals(body))
    }
    StudioSession().use { legs ->
        val project=legs.save(); val packet=legs.preview; val glb=legs.export(1)!!
        val body=legs.uniforms(384,384)!!
        fun cameraFile(value:FloatArray,name:String) {
            val buffer=java.nio.ByteBuffer.allocate(48).order(java.nio.ByteOrder.LITTLE_ENDIAN)
            value.forEach { buffer.putFloat(it) }
            File(args[0],"kotlin-$name.camera").writeBytes(buffer.array())
        }
        legs.frameLowerBody()
        val focus=legs.uniforms(384,384)!!
        check(focus[4]==1.9f && kotlin.math.abs(focus[5]-.4775f)<.000001f && kotlin.math.abs(focus[8])<.000001f)
        cameraFile(focus,"lower-body")
        check(legs.save().contentEquals(project) && legs.preview===packet && legs.export(1)!!.contentEquals(glb) && legs.undo()==0)
        check(legs.markReference()==0 && legs.set(0,24,1000)==1 && legs.set(2,23,450)==1 && legs.set(2,6,450)==1)
        val posed=legs.uniforms(384,384)!!
        check(kotlin.math.abs(posed[8]-focus[8])>.02f && kotlin.math.abs(posed[9]-focus[9])>.02f)
        cameraFile(posed,"posed-legs")
        val posedProject=legs.save(); val posedPacket=legs.preview.data()
        File(args[0],"kotlin-posed-legs.formwright").writeBytes(posedProject)
        val buf=legs.preview.data()
        File(args[0],"kotlin-posed-legs.preview").writeBytes(ByteArray(buf.remaining()).also{buf.get(it)})
        File(args[0],"kotlin-posed-legs.glb").writeBytes(legs.export(1)!!)
        File(args[0],"kotlin-posed-legs-rigged.glb").writeBytes(legs.export(2)!!)
        check(legs.toggleComparison()==1 && legs.uniforms(384,384)!!.contentEquals(focus) && legs.save().contentEquals(posedProject))
        check(legs.toggleComparison()==1 && legs.uniforms(384,384)!!.contentEquals(posed) && legs.preview.data()==posedPacket)
        legs.frameFace(false)
        check(legs.uniforms(384,384)!!.contentEquals(body))
    }
    StudioSession().use { feet ->
        val body=feet.uniforms(384,384)!!
        val project=feet.save()
        val packet=feet.preview
        val glb=feet.export(1)!!
        fun cameraFile(value:FloatArray,name:String) {
            val buffer=java.nio.ByteBuffer.allocate(48).order(java.nio.ByteOrder.LITTLE_ENDIAN)
            value.forEach { buffer.putFloat(it) }
            File(args[0],"kotlin-$name.camera").writeBytes(buffer.array())
        }
        feet.frameFoot(true)
        val left=feet.uniforms(384,384)!!
        check(left.size==12 && left[4]==.60f && left[8] < -.09f)
        cameraFile(left,"left-foot")
        feet.frameFoot(false)
        val right=feet.uniforms(384,384)!!
        check(right[8]==-left[8] && right[5]==left[5] && right[9]==left[9])
        cameraFile(right,"right-foot")
        check(feet.preview===packet && feet.save().contentEquals(project) && feet.export(1)!!.contentEquals(glb) && feet.undo()==0)
        feet.frameFace(false)
        check(feet.uniforms(384,384)!!.contentEquals(body))
        check(feet.markReference()==0 && feet.set(0,11,1000)==1 && feet.set(2,6,550)==1)
        feet.frameFoot(true)
        val posed=feet.uniforms(384,384)!!
        check(kotlin.math.abs(posed[9]-left[9])>.05f)
        cameraFile(posed,"posed-foot")
        val posedProject=feet.save()
        val posedPacket=feet.preview
        File(args[0],"kotlin-posed-foot.formwright").writeBytes(posedProject)
        val preview=posedPacket.data()
        File(args[0],"kotlin-posed-foot.preview").writeBytes(ByteArray(preview.remaining()).also{preview.get(it)})
        File(args[0],"kotlin-posed-foot.glb").writeBytes(feet.export(1)!!)
        File(args[0],"kotlin-posed-foot-rigged.glb").writeBytes(feet.export(2)!!)
        check(feet.toggleComparison()==1 && feet.uniforms(384,384)!!.contentEquals(left))
        val referencePacket=feet.preview.data()
        val originalPacket=packet.data()
        check(referencePacket==originalPacket && feet.save().contentEquals(posedProject))
        check(feet.toggleComparison()==1 && feet.uniforms(384,384)!!.contentEquals(posed))
        check(feet.preview.data()==posedPacket.data())
        feet.orbit(.8f,0f)
        val orbit=feet.uniforms(384,384)!!
        check(orbit[8]==posed[8] && orbit[9]==posed[9] && orbit[0]!=posed[0])
        feet.frameFace(false)
        check(feet.uniforms(384,384)!!.contentEquals(body))
    }
    StudioSession().use { projection ->
        val project=projection.save()
        val preview=projection.preview
        val glb=projection.export(1)!!
        val perspective=projection.uniforms(384,384)!!
        check(!projection.orthographic && perspective[10]==0f)
        projection.toggleProjection()
        val ortho=projection.uniforms(384,384)!!
        check(projection.orthographic && ortho[10]==1f)
        check(ortho.copyOfRange(0,10).contentEquals(perspective.copyOfRange(0,10)) && ortho[11]==perspective[11])
        fun cameraFile(value:FloatArray,name:String) {
            val buffer=java.nio.ByteBuffer.allocate(48).order(java.nio.ByteOrder.LITTLE_ENDIAN)
            value.forEach { buffer.putFloat(it) }
            File(args[0],"kotlin-$name.camera").writeBytes(buffer.array())
        }
        cameraFile(ortho,"orthographic-body")
        projection.frameFoot(true)
        val foot=projection.uniforms(384,384)!!
        check(foot[10]==1f && foot[8] < -.09f)
        cameraFile(foot,"orthographic-left-foot")
        projection.frameFace(false)
        check(projection.uniforms(384,384)!!.contentEquals(ortho))
        projection.toggleProjection()
        check(projection.uniforms(384,384)!!.contentEquals(perspective))
        check(projection.preview===preview && projection.save().contentEquals(project) && projection.export(1)!!.contentEquals(glb) && projection.undo()==0)
    }
    StudioSession().use { angles ->
        val project=angles.save(); val packet=angles.preview; val glb=angles.export(1)!!
        angles.frameFace(true); angles.toggleProjection()
        val front=angles.uniforms(384,384)!!
        for ((angle,name) in listOf(ViewAngle.FRONT to "front",ViewAngle.LEFT to "left",ViewAngle.BACK to "back",ViewAngle.RIGHT to "right")) {
            angles.orient(angle)
            val camera=angles.uniforms(384,384)!!
            val expected=listOf(floatArrayOf(0f,1f),floatArrayOf(1f,0f),floatArrayOf(0f,-1f),floatArrayOf(-1f,0f))[angle.ordinal]
            check(camera[0]==expected[0] && camera[1]==expected[1])
            check(camera[2]==0f && camera[3]==1f && camera.copyOfRange(4,12).contentEquals(front.copyOfRange(4,12)))
            val buffer=java.nio.ByteBuffer.allocate(48).order(java.nio.ByteOrder.LITTLE_ENDIAN)
            camera.forEach { buffer.putFloat(it) }
            File(args[0],"kotlin-angle-$name.camera").writeBytes(buffer.array())
        }
        angles.orbit(.8f,.2f); angles.orient(ViewAngle.FRONT)
        check(angles.uniforms(384,384)!!.contentEquals(front))
        angles.zoom(1.25f)
        val zoomed=angles.uniforms(384,384)!!
        angles.orient(ViewAngle.LEFT); angles.orbit(0f,0f)
        check(angles.uniforms(384,384)!![1]==0f)
        angles.orient(ViewAngle.FRONT)
        check(angles.uniforms(384,384)!!.contentEquals(zoomed) && zoomed[4]<front[4])
        angles.orient(ViewAngle.BACK); angles.frameFace(true)
        check(angles.uniforms(384,384)!!.contentEquals(front))
        check(angles.preview===packet && !angles.hasUnsavedEdits() && angles.save().contentEquals(project) && angles.export(1)!!.contentEquals(glb) && angles.undo()==0)
    }
    StudioSession().use { studio ->
        val neutral = studio.preview
        val neutralBytes = ByteArray(neutral.data().remaining())
        neutral.data().get(neutralBytes)
        File(args[0], "kotlin-neutral.preview").writeBytes(neutralBytes)
        val camera = studio.uniforms(384,384)!!
        val neutralProject=studio.save()
        for((index,name) in listOf(1 to "soft",2 to "raking")) {
            studio.cycleLight()
            val lit=studio.uniforms(384,384)!!
            check(lit[11]==index.toFloat() && lit.copyOfRange(0,11).contentEquals(camera.copyOfRange(0,11)))
            check(studio.preview===neutral && studio.save().contentEquals(neutralProject) && !studio.hasUnsavedEdits())
            val buffer=java.nio.ByteBuffer.allocate(48).order(java.nio.ByteOrder.LITTLE_ENDIAN)
            lit.forEach { buffer.putFloat(it) }
            File(args[0],"kotlin-light-$name.camera").writeBytes(buffer.array())
        }
        studio.cycleLight()
        check(studio.uniforms(384,384)!!.contentEquals(camera) && studio.undo()==0)
        studio.frameFace(true)
        val faceCamera=studio.uniforms(384,384)!!
        check(faceCamera[4]==.95f && faceCamera[5]>1.6f && studio.preview === neutral)
        File(args[0],"kotlin-face-camera.txt").writeText("${faceCamera[4]} ${faceCamera[5]}\n")
        check(studio.save().contentEquals(neutralProject))
        studio.frameFace(false)
        check(studio.uniforms(384,384)!!.contentEquals(camera))
        studio.orbit(.8f, 0f)
        studio.zoom(1.2f)
        check(studio.preview === neutral)
        check(!camera.contentEquals(studio.uniforms(384,384)!!))
        val beforeInvalid = studio.uniforms(384,384)!!
        studio.orbit(Float.NaN, 0f)
        studio.zoom(-1f)
        check(beforeInvalid.contentEquals(studio.uniforms(384,384)!!))
        check(studio.uniforms(0,384) == null)
        check(studio.set(0,0,350) == 1)
        val edited = studio.preview
        check(edited !== neutral)
        check(studio.set(0,0,350) == 0 && studio.preview === edited)
        check(studio.set(0,0,1001) == -1 && studio.preview === edited)
        val saved = studio.save()
        check(!studio.open(byteArrayOf(1,2,3)) && studio.preview === edited)
        check(studio.undo() == 1 && studio.preview !== edited)
        check(studio.redo() == 1 && studio.get(0,0) == 350)
        check(studio.open(saved) && studio.undo() == 0)
    }
    NativeModel().use { extended ->
        for (index in 12..<16) check(extended.set(0,index,500)==1)
        val v6=extended.export(0)!!
        check(v6.size==90 && v6.copyOfRange(0,8).decodeToString()=="FWRIGHT6")
        NativeModel().use { second -> check(second.restore(v6) && second.export(0)!!.contentEquals(v6)) }
        File(args[0],"kotlin-v6.formwright").writeBytes(v6)
        File(args[0],"kotlin-v6.glb").writeBytes(extended.export(1)!!)
    }
    NativeModel().use { preset ->
        check(preset.set(1,0,4)==1 && preset.set(2,3,400)==1)
        val before=preset.export(0)!!
        check(preset.preset(2)==1 && preset.preset(2)==0)
        val after=preset.export(0)!!
        check(preset.get(1,0)==4 && preset.get(2,3)==400)
        check(preset.undo()==1 && preset.export(0)!!.contentEquals(before))
        check(preset.preset(-1)==-1 && preset.redo()==1)
        check(preset.export(0)!!.contentEquals(after))
        File(args[0],"kotlin-preset.formwright").writeBytes(after)
        File(args[0],"kotlin-preset.glb").writeBytes(preset.export(1)!!)
    }
    NativeModel().use { tank ->
        val before=tank.export(0)!!
        check(tank.set(1,3,2)==1)
        val after=tank.export(0)!!
        check(tank.get(1,3)==2)
        File(args[0],"kotlin-tank.formwright").writeBytes(after)
        File(args[0],"kotlin-tank.glb").writeBytes(tank.export(1)!!)
        File(args[0],"kotlin-tank-rigged.glb").writeBytes(tank.export(2)!!)
        val preview=tank.preview()!!.data()
        File(args[0],"kotlin-tank.preview").writeBytes(ByteArray(preview.remaining()).also { preview.get(it) })
        check(tank.undo()==1 && tank.export(0)!!.contentEquals(before))
        check(tank.redo()==1 && tank.export(0)!!.contentEquals(after))
    }
    StudioSession().use { studio ->
        val initial=studio.preview
        check(studio.toggleComparison()==0)
        check(studio.set(0,0,400)==1)
        val edited=studio.preview
        val working=studio.save()
        val export=studio.export(1)!!
        check(studio.toggleComparison()==1 && studio.isComparing())
        check(studio.preview.data()==initial.data())
        check(studio.save().contentEquals(working) && studio.export(1)!!.contentEquals(export))
        check(studio.toggleComparison()==1 && !studio.isComparing() && studio.preview.data()==edited.data())
        val held=studio.preview
        check(studio.markReference()==1 && studio.preview===held)
        check(studio.undo()==1 && studio.toggleComparison()==1)
        check(studio.preview.data()==edited.data())
        check(studio.redo()==1 && !studio.isComparing())
    }
    StudioSession().use { studio ->
        check(studio.poseTool(0)==0 && studio.poseTool(1)==0)
        check(studio.set(0,0,300)==1)
        val initial=studio.save()
        check(studio.set(2,3,600)==1)
        val left=studio.save()
        check(studio.poseTool(0)==1 && studio.get(2,4)==600 && studio.get(2,3)==0)
        val right=studio.save()
        check(studio.poseTool(-1)==-1 && studio.save().contentEquals(right))
        File(args[0],"kotlin-mirror.formwright").writeBytes(right)
        File(args[0],"kotlin-mirror.glb").writeBytes(studio.export(1)!!)
        check(studio.poseTool(1)==1 && studio.save().contentEquals(initial))
        check(studio.undo()==1 && studio.save().contentEquals(right))
        check(studio.undo()==1 && studio.save().contentEquals(left))
    }
    NativeModel().use { gaze ->
        val neutral=gaze.export(0)!!
        val neutralMesh=gaze.export(1)!!
        check(gaze.set(2,19,300)==1 && gaze.set(2,20,200)==1)
        val saved=gaze.export(0)!!
        check(saved.size==107 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHTE")
        NativeModel().use { reopened -> check(reopened.restore(saved) && reopened.export(0)!!.contentEquals(saved)) }
        File(args[0],"kotlin-gaze.formwright").writeBytes(saved)
        File(args[0],"kotlin-gaze.glb").writeBytes(gaze.export(1)!!)
        File(args[0],"kotlin-gaze-rigged.glb").writeBytes(gaze.export(2)!!)
        StudioSession().use { studio ->
            val initial=studio.preview.data()
            check(studio.open(saved) && studio.get(2,19)==300 && studio.get(2,20)==200)
            val packet=studio.preview.data()
            check(packet!=initial)
            File(args[0],"kotlin-gaze.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
            check(studio.poseTool(1)==1 && studio.preview.data()==initial)
        }
        check(gaze.set(2,19,0)==1 && gaze.set(2,20,0)==1)
        check(gaze.export(0)!!.contentEquals(neutral) && gaze.export(1)!!.contentEquals(neutralMesh))
    }
    NativeModel().use { face ->
        val neutral=face.export(0)!!
        check(face.set(0,16,1000)==1)
        val smile=face.export(0)!!
        check(smile.size==92 && smile.copyOfRange(0,8).decodeToString()=="FWRIGHT7")
        NativeModel().use { saved -> check(saved.restore(smile) && saved.export(0)!!.contentEquals(smile)) }
        File(args[0],"kotlin-smile.formwright").writeBytes(smile)
        File(args[0],"kotlin-smile.glb").writeBytes(face.export(1)!!)
        File(args[0],"kotlin-smile-rigged.glb").writeBytes(face.export(2)!!)
        val packet=face.preview()!!.data()
        File(args[0],"kotlin-smile.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(face.undo()==1 && face.export(0)!!.contentEquals(neutral))
    }
    NativeModel().use { hair ->
        val original=hair.export(0)!!
        check(hair.set(1,4,4)==1 && hair.set(1,2,2)==1)
        val saved=hair.export(0)!!;check(saved.size==93 && saved[46].toInt()==4)
        File(args[0],"kotlin-hair-color.formwright").writeBytes(saved)
        File(args[0],"kotlin-hair-color.glb").writeBytes(hair.export(1)!!)
        File(args[0],"kotlin-hair-color-rigged.glb").writeBytes(hair.export(2)!!)
        val packet=hair.preview()!!.data();File(args[0],"kotlin-hair-color.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(hair.undo()==1 && hair.undo()==1 && hair.export(0)!!.contentEquals(original))
    }
    StudioSession().use { sizes ->
        val neutral=sizes.export(0)!!
        check(sizes.rigDimensions()==listOf(348,172,422,816))
        check(sizes.export(0)!!.contentEquals(neutral))
        check(sizes.set(0,1,1000)==1 && sizes.rigDimensions()[0]==393)
        check(sizes.undo()==1 && sizes.export(0)!!.contentEquals(neutral))
    }
    StudioSession().use { coiled ->
        val neutral=coiled.export(0)!!
        check(coiled.set(1,2,4)==1 && coiled.text(1,2)=="Coiled crop")
        val crop=coiled.export(0)!!
        check(crop.size==123 && crop.copyOfRange(0,8).decodeToString()=="FWRIGHTL" && crop[60].toInt()==4)
        File(args[0],"kotlin-coiled.formwright").writeBytes(crop)
        File(args[0],"kotlin-coiled.glb").writeBytes(coiled.export(1)!!)
        File(args[0],"kotlin-coiled-rigged.glb").writeBytes(coiled.export(2)!!)
        val packet=coiled.preview.data();File(args[0],"kotlin-coiled.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        NativeModel().use { other -> check(other.restore(crop) && other.export(0)!!.contentEquals(crop)) }
        check(coiled.set(1,2,0)==1 && coiled.export(0)!!.contentEquals(neutral))
        check(coiled.undo()==1 && coiled.export(0)!!.contentEquals(crop))
    }
    StudioSession().use { bob ->
        val neutral=bob.export(0)!!
        check(bob.set(1,2,5)==1 && bob.text(1,2)=="Rounded bob")
        val rounded=bob.export(0)!!
        check(rounded.size==123 && rounded.copyOfRange(0,8).decodeToString()=="FWRIGHTM" && rounded[60].toInt()==5)
        File(args[0],"kotlin-bob.formwright").writeBytes(rounded)
        File(args[0],"kotlin-bob.glb").writeBytes(bob.export(1)!!)
        File(args[0],"kotlin-bob-rigged.glb").writeBytes(bob.export(2)!!)
        val packet=bob.preview.data();File(args[0],"kotlin-bob.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        NativeModel().use { other -> check(other.restore(rounded) && other.export(0)!!.contentEquals(rounded)) }
        check(bob.set(1,2,0)==1 && bob.export(0)!!.contentEquals(neutral))
        check(bob.undo()==1 && bob.export(0)!!.contentEquals(rounded))
    }
    NativeModel().use { lips ->
        val neutral=lips.export(0)!!
        check(lips.set(0,17,1000)==1)
        val saved=lips.export(0)!!; check(saved.size==95 && saved.copyOfRange(0,8).decodeToString()=="FWRIGHT9")
        NativeModel().use { other -> check(other.restore(saved) && other.export(0)!!.contentEquals(saved)) }
        File(args[0],"kotlin-lips.formwright").writeBytes(saved)
        File(args[0],"kotlin-lips.glb").writeBytes(lips.export(1)!!)
        File(args[0],"kotlin-lips-rigged.glb").writeBytes(lips.export(2)!!)
        val packet=lips.preview()!!.data();File(args[0],"kotlin-lips.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(lips.set(0,17,0)==1 && lips.export(0)!!.contentEquals(neutral))
        check(lips.undo()==1 && lips.export(0)!!.contentEquals(saved))
        check(lips.set(0,16,0)==0)
        check(lips.undo()==1 && lips.export(0)!!.contentEquals(neutral))
    }
    StudioSession().use { cage ->
        check(cage.set(0,5,500)==1)
        val saved=cage.save()
        val ordinary=cage.export(1)!!
        val rigged=cage.export(2)!!
        check(cage.exportCage(-1)==null)
        File(args[0],"kotlin-JawWidth.cage.glb").writeBytes(cage.exportCage(5)!!)
        File(args[0],"kotlin-ThighGirth.cage.glb").writeBytes(cage.exportCage(24)!!)
        check(cage.save().contentEquals(saved) && cage.export(1)!!.contentEquals(ordinary) && cage.export(2)!!.contentEquals(rigged))
        check(cage.undo()==1 && cage.get(0,5)==0)
    }
    StudioSession().use { document ->
        check(document.set(0,5,500)==1)
        val saved=document.save()
        val baseline=document.savedBaseline()
        check(document.documentExport(1,-1)!!.contentEquals(document.export(1)!!))
        check(document.documentExport(2,-1)!!.contentEquals(document.export(2)!!))
        check(document.documentExport(3,-1)!!.contentEquals(saved))
        check(document.documentExport(5,-1)!!.contentEquals(document.export(5)!!))
        check(document.documentExport(6,5)!!.contentEquals(document.exportCage(5)!!))
        check(document.documentExport(6,24)!!.contentEquals(document.exportCage(24)!!))
        check(document.documentExport(6,25)==null && document.documentExport(6,-1)==null)
        for(kind in listOf(-1,0,4,7,8,9,Int.MAX_VALUE)) check(document.documentExport(kind,5)==null)
        check(document.save().contentEquals(saved) && document.savedBaseline().contentEquals(baseline))
        check(document.undo()==1 && !document.hasUnsavedEdits())
    }
    StudioSession().use { facePreset ->
        check(facePreset.set(0,0,500)==1 && facePreset.set(0,16,300)==1)
        val before=facePreset.save()
        for(index in 1..3) {
            check(facePreset.facePreset(index)==1)
            check(facePreset.get(0,0)==500 && facePreset.get(0,16)==300)
            File(args[0],"kotlin-face-preset-$index.formwright").writeBytes(facePreset.save())
            File(args[0],"kotlin-face-preset-$index.glb").writeBytes(facePreset.export(1)!!)
            check(facePreset.facePreset(index)==0 && facePreset.facePreset(-1)==-1)
            check(facePreset.undo()==1 && facePreset.save().contentEquals(before))
        }
    }
    StudioSession().use { posePreset ->
        check(posePreset.set(0,0,500)==1 && posePreset.set(1,2,2)==1)
        val before=posePreset.save()
        for(index in 1..3) {
            check(posePreset.posePreset(index)==1)
            check(posePreset.get(0,0)==500 && posePreset.get(1,2)==2)
            File(args[0],"kotlin-pose-preset-$index.formwright").writeBytes(posePreset.save())
            File(args[0],"kotlin-pose-preset-$index.glb").writeBytes(posePreset.export(1)!!)
            File(args[0],"kotlin-pose-preset-$index-rigged.glb").writeBytes(posePreset.export(2)!!)
            check(posePreset.posePreset(index)==0 && posePreset.posePreset(-1)==-1)
            check(posePreset.undo()==1 && posePreset.save().contentEquals(before))
        }
    }
    StudioSession().use { expressionPreset ->
        check(expressionPreset.set(0,0,100)==1 && expressionPreset.set(2,1,150)==1 && expressionPreset.set(1,2,5)==1)
        val before=expressionPreset.save()
        for(index in 1..3) {
            check(expressionPreset.expressionPreset(index)==1)
            check(expressionPreset.get(0,0)==100 && expressionPreset.get(2,1)==150 && expressionPreset.get(1,2)==5)
            File(args[0],"kotlin-expr-preset-$index.formwright").writeBytes(expressionPreset.save())
            File(args[0],"kotlin-expr-preset-$index.glb").writeBytes(expressionPreset.export(1)!!)
            File(args[0],"kotlin-expr-preset-$index-rigged.glb").writeBytes(expressionPreset.export(2)!!)
            val packet=expressionPreset.preview.data()
            File(args[0],"kotlin-expr-preset-$index.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
            check(expressionPreset.expressionPreset(index)==0 && expressionPreset.expressionPreset(-1)==-1)
            check(expressionPreset.undo()==1 && expressionPreset.save().contentEquals(before))
        }
    }
    StudioSession().use { bodyPreset ->
        check(bodyPreset.facePreset(2)==1 && bodyPreset.expressionPreset(2)==1 && bodyPreset.set(1,2,5)==1 && bodyPreset.posePreset(1)==1)
        val before=bodyPreset.save()
        check(bodyPreset.bodyPreset(2)==1)
        check(bodyPreset.get(0,1)==500 && bodyPreset.get(0,5)==600 && bodyPreset.get(0,20)==350 && bodyPreset.get(2,1)==120 && bodyPreset.get(1,2)==5)
        val bodyBytes=bodyPreset.save()
        File(args[0],"kotlin-body-only.formwright").writeBytes(bodyBytes)
        File(args[0],"kotlin-body-only.glb").writeBytes(bodyPreset.export(1)!!)
        File(args[0],"kotlin-body-only-rigged.glb").writeBytes(bodyPreset.export(2)!!)
        val packet=bodyPreset.preview.data()
        File(args[0],"kotlin-body-only.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(bodyPreset.bodyPreset(2)==0 && bodyPreset.bodyPreset(-1)==-1)
        check(bodyPreset.undo()==1 && bodyPreset.save().contentEquals(before))
        check(bodyPreset.redo()==1 && bodyPreset.save().contentEquals(bodyBytes))
    }
    StudioSession().use { headPitch ->
        val neutral=headPitch.save()
        check(headPitch.set(2,25,300)==1 && headPitch.get(2,25)==300 && headPitch.get(2,0)==0)
        val pitched=headPitch.save()
        check(pitched.size==125 && pitched.copyOfRange(0,8).decodeToString()=="FWRIGHTN")
        File(args[0],"kotlin-head-pitch.formwright").writeBytes(pitched)
        File(args[0],"kotlin-head-pitch.glb").writeBytes(headPitch.export(1)!!)
        File(args[0],"kotlin-head-pitch-rigged.glb").writeBytes(headPitch.export(2)!!)
        val packet=headPitch.preview.data()
        File(args[0],"kotlin-head-pitch.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(headPitch.set(2,25,301)==-1 && headPitch.save().contentEquals(pitched))
        check(headPitch.undo()==1 && headPitch.save().contentEquals(neutral))
        check(headPitch.redo()==1 && headPitch.save().contentEquals(pitched))
    }
    StudioSession().use { headRoll ->
        val neutral=headRoll.save()
        check(headRoll.set(2,26,250)==1 && headRoll.get(2,26)==250 && headRoll.get(2,25)==0 && headRoll.get(2,0)==0)
        val rolled=headRoll.save()
        check(rolled.size==127 && rolled.copyOfRange(0,8).decodeToString()=="FWRIGHTO")
        File(args[0],"kotlin-head-roll.formwright").writeBytes(rolled)
        File(args[0],"kotlin-head-roll.glb").writeBytes(headRoll.export(1)!!)
        File(args[0],"kotlin-head-roll-rigged.glb").writeBytes(headRoll.export(2)!!)
        val packet=headRoll.preview.data()
        File(args[0],"kotlin-head-roll.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        check(headRoll.set(2,26,251)==-1 && headRoll.save().contentEquals(rolled))
        check(headRoll.undo()==1 && headRoll.save().contentEquals(neutral))
        check(headRoll.redo()==1 && headRoll.save().contentEquals(rolled))
    }
    StudioSession().use { sourcePose ->
        check(sourcePose.set(0,4,-1000)==1 && sourcePose.set(1,0,1)==1)
        check(sourcePose.set(2,25,300)==1 && sourcePose.set(2,26,-250)==1)
        val poseSourceBytes=sourcePose.save()
        StudioSession().use { copyTarget ->
            check(copyTarget.set(0,4,1000)==1 && copyTarget.set(1,0,4)==1 && copyTarget.set(1,2,5)==1)
            check(copyTarget.set(2,9,950)==1)
            val beforeCopy=copyTarget.save()
            val beforePacket=copyTarget.preview
            check(copyTarget.copyPose(byteArrayOf(1,2,3))== -1 && copyTarget.preview===beforePacket)
            check(copyTarget.copyPose(ByteArray(128))== -1 && copyTarget.save().contentEquals(beforeCopy))
            check(copyTarget.copyPose(poseSourceBytes)==1 && copyTarget.preview!==beforePacket)
            val copiedPose=copyTarget.save()
            val copiedPacket=copyTarget.preview
            check(copyTarget.get(0,4)==1000 && copyTarget.get(1,0)==4 && copyTarget.get(1,2)==5 && copyTarget.get(2,9)==0)
            check(copyTarget.get(2,25)==300 && copyTarget.get(2,26)== -250)
            check(copyTarget.copyPose(poseSourceBytes)==0 && copyTarget.preview===copiedPacket)
            check(copyTarget.undo()==1 && copyTarget.save().contentEquals(beforeCopy))
            check(copyTarget.redo()==1 && copyTarget.save().contentEquals(copiedPose))
            check(sourcePose.save().contentEquals(poseSourceBytes))
            File(args[0],"kotlin-copied-pose.formwright").writeBytes(copiedPose)
            File(args[0],"kotlin-copied-pose.glb").writeBytes(copyTarget.export(1)!!)
            File(args[0],"kotlin-copied-pose-rigged.glb").writeBytes(copyTarget.export(2)!!)
            val packet=copyTarget.preview.data()
            File(args[0],"kotlin-copied-pose.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        }
    }
    StudioSession().use { shapeSource ->
        check(shapeSource.set(0,4,-1000)==1 && shapeSource.set(0,0,-1000)==1 && shapeSource.set(0,20,-1000)==1)
        check(shapeSource.set(1,0,1)==1 && shapeSource.set(2,26,-250)==1)
        val shapeBytes=shapeSource.save()
        StudioSession().use { shapeTarget ->
            check(shapeTarget.set(0,4,1000)==1 && shapeTarget.set(0,0,1000)==1 && shapeTarget.set(0,16,100)==1 && shapeTarget.set(0,20,350)==1)
            check(shapeTarget.set(1,0,4)==1 && shapeTarget.set(1,2,5)==1 && shapeTarget.set(2,26,250)==1)
            val beforeShape=shapeTarget.save()
            val beforePacket=shapeTarget.preview
            check(shapeTarget.copyShape(shapeBytes,99)== -1 && shapeTarget.copyShape(byteArrayOf(1,2),0)== -1)
            check(shapeTarget.copyShape(ByteArray(128),1)== -1 && shapeTarget.preview===beforePacket && shapeTarget.save().contentEquals(beforeShape))
            check(shapeTarget.copyShape(shapeBytes,1)==1 && shapeTarget.get(0,4)== -1000 && shapeTarget.get(0,0)==1000 && shapeTarget.get(0,20)==350)
            check(shapeTarget.copyShape(shapeBytes,0)==1 && shapeTarget.get(0,0)== -1000 && shapeTarget.get(2,26)==250 && shapeTarget.get(1,2)==5)
            val copiedShape=shapeTarget.save()
            val copiedPacket=shapeTarget.preview
            check(shapeTarget.copyShape(shapeBytes,0)==0 && shapeTarget.preview===copiedPacket)
            check(shapeTarget.undo()==1 && shapeTarget.undo()==1 && shapeTarget.save().contentEquals(beforeShape))
            check(shapeTarget.redo()==1 && shapeTarget.redo()==1 && shapeTarget.save().contentEquals(copiedShape))
            check(shapeSource.save().contentEquals(shapeBytes))
            File(args[0],"kotlin-copied-shape.formwright").writeBytes(copiedShape)
            File(args[0],"kotlin-copied-shape.glb").writeBytes(shapeTarget.export(1)!!)
            File(args[0],"kotlin-copied-shape-rigged.glb").writeBytes(shapeTarget.export(2)!!)
            val packet=shapeTarget.preview.data()
            File(args[0],"kotlin-copied-shape.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        }
    }
    StudioSession().use { exprSource ->
        check(exprSource.set(0,4,-1000)==1 && exprSource.set(0,20,350)==1 && exprSource.set(0,21,600)==1)
        val exprBytes=exprSource.save()
        StudioSession().use { exprTarget ->
            check(exprTarget.set(0,4,1000)==1 && exprTarget.set(0,16,450)==1)
            check(exprTarget.set(1,2,5)==1 && exprTarget.set(2,26,250)==1)
            val beforeExpr=exprTarget.save()
            val beforePacket=exprTarget.preview
            check(exprTarget.copyExpression(byteArrayOf(1,2))== -1 && exprTarget.copyExpression(ByteArray(128))== -1)
            check(exprTarget.preview===beforePacket && exprTarget.save().contentEquals(beforeExpr))
            check(exprTarget.copyExpression(exprBytes)==1 && exprTarget.get(0,4)==1000 && exprTarget.get(0,16)==0 && exprTarget.get(0,20)==350 && exprTarget.get(0,21)==600)
            check(exprTarget.get(1,2)==5 && exprTarget.get(2,26)==250)
            val copiedExpr=exprTarget.save()
            val copiedPacket=exprTarget.preview
            check(exprTarget.copyExpression(exprBytes)==0 && exprTarget.preview===copiedPacket)
            check(exprTarget.undo()==1 && exprTarget.save().contentEquals(beforeExpr))
            check(exprTarget.copyExpression(beforeExpr)==0 && exprTarget.redo()==1 && exprTarget.save().contentEquals(copiedExpr))
            check(exprSource.save().contentEquals(exprBytes))
            File(args[0],"kotlin-copied-expression.formwright").writeBytes(copiedExpr)
            File(args[0],"kotlin-copied-expression.glb").writeBytes(exprTarget.export(1)!!)
            File(args[0],"kotlin-copied-expression-rigged.glb").writeBytes(exprTarget.export(2)!!)
            val packet=exprTarget.preview.data()
            File(args[0],"kotlin-copied-expression.preview").writeBytes(ByteArray(packet.remaining()).also{packet.get(it)})
        }
    }
    println("Kotlin JVM native host smoke passed")
}
