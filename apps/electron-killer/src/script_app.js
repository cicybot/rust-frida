//DO NOT CHANGE IT!!!!!!!!!!!!!!!!!!! below
const is_dev = false;
const recv_answer_adr = '';
///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!! above

let render_frame_host_main = !is_dev ? undefined : "";
const DEFAULT_FUNC_ENTRY = "55 89 e5 53 57 56"
let open_dev_tools_ecx;
let answer_result = {}
let exec_code = ""
const m = Process.enumerateModules()[0]

function findInReadableRanges(pattern) {
    return Memory.scanSync(m.base, m.size, pattern);
}

const formatTmpCode= (code)=>{
    return `
(()=>{
    const sc_tmp = document.getElementById("sc_tmp")
    if(sc_tmp){
        sc_tmp.remove();
    }
    if(!document.getElementById("sc_tmp")){
        const script = document.createElement("script");
        script.id='sc_tmp'
        script.innerHTML = \`
window.__log = (...args) => {
    console.log("[D]", ...args);
}
(()=>{@code@})()
        document.getElementById("sc_tmp").remove()
\`
        document.body.appendChild(script);
    }
})()

`.replace("@code@",code)
}

const CODE_init = `
(()=>{
    const sc = document.getElementById("sc")
    if(sc){
        sc.remove();
    }
    if(!document.getElementById("sc")){
        const script = document.createElement("script");
        script.id='sc'
        script.innerHTML = \`window._debug = ${is_dev ? "true":"false"};console.log(123)\`
        setTimeout(()=>{
            document.body.appendChild(script);
        },100)
    }
})()
    `
function getJsU16string(jsCode,dataPtr,u16stringStruct){
    const codes = [];
    for (let i = 0; i < jsCode.length; i++) {
        codes.push(jsCode.charCodeAt(i));
    }

    codes.forEach((c, index) => {
        dataPtr.add(index * 2).writeU16(c);
    });
    const size = codes.length
    // console.log("size:",size)
    // console.log("dataPtr:",dataPtr)
    let x = 9

    const threshold = Math.ceil((size + 1) / 4) * 4; // Next multiple of 4
    x = threshold + 1;

    u16stringStruct.add(8).writePointer(dataPtr);
    u16stringStruct.add(4).writeU16(codes.length);
    u16stringStruct.add(0).writeU16(x);
    return  u16stringStruct
}

function find_func_entry_by_string(str,options,dbg){
    dbg && console.log("[+] STR:",str)
    let {
        sub_offset,
        addressOffset,
        sub_scan_offset,
        str_index,
        invoke_index,
        func_entry,
        patternCb,
        nativeFunctionParams,
        onEnter,onLeave
    } =options
    if(func_entry === undefined){
        func_entry = DEFAULT_FUNC_ENTRY
    }
    dbg && console.log("[+] FUNC ENTRY:",func_entry)

    if(sub_offset === undefined){
        sub_offset = 0x0
    }
    if(sub_scan_offset === undefined){
        sub_scan_offset = 0x512
    }
    if(str_index === undefined){
        str_index = 0
    }
    if(invoke_index === undefined){
        invoke_index = 0
    }
    if(patternCb === undefined){
        patternCb = (parttern)=>{return `${parttern}`}
    }
    dbg && console.log("[+] patternCb:",patternCb("##"))

    const str_hex = stringToAsciiHex(str)

    dbg && console.log("[+] str_hex:",str_hex)
    const str_pattern = new MatchPattern(str_hex)
    const res = {
        str,
        str_hex,
        pattern_match:Memory.scanSync(m.base, m.size, str_pattern)
    }

    dbg && console.log("[+] [>>>>pattern_match<<<<] length:",res['pattern_match'].length)


    let func_address = null
    let _func = null
    let error = null
    try {
        const strPointer = res['pattern_match'][str_index]
        dbg && console.log("[+] pattern_match str_index:",str_index)
        dbg && console.log("[+] strPointer:",strPointer.address.toMatchPattern())
        const str_invoke_adr_list = Memory.scanSync(m.base, m.size, patternCb(`${strPointer.address.toMatchPattern()}`).trim())
        const invokePointer = str_invoke_adr_list[invoke_index]

        dbg && console.log("[+] invoke_index:",invoke_index)
        dbg && console.log("[+] addressOffset:",addressOffset)
        dbg && console.log("[+] invoke_index address:",invokePointer.address)
        dbg && console.log("[+] sub_offset:","0x"+sub_offset.toString(16))

        if(addressOffset){
            func_address = addressOffset(invokePointer.address)
        }else{
            func_address = invokePointer.address.sub(sub_offset)
        }
        dbg && console.log("[+] FUNC ADR:",func_address)

        if(func_address){
            if(onEnter ||onLeave){
                Interceptor.attach(func_address, {
                    onEnter,onLeave
                })
            }
            if(nativeFunctionParams){
                let {returnType,argsType,callType} = nativeFunctionParams
                if(!returnType){
                    returnType = "void"
                }
                if(!argsType){
                    argsType = ['pointer']
                }

                if(!callType){
                    callType = "thiscall"
                }

                _func = new NativeFunction(
                    func_address,
                    returnType,
                    argsType,
                    callType
                )
            }

        }
    } catch (error) {
        error = error.message
    }

    Boolean(Boolean(dbg && error) || error) && console.log("[-] ERR:",error)
    return {address:func_address,nativeFunc:_func,error}
}

const DidAddMessageToConsole = find_func_entry_by_string("-console-message\0",{
    patternCb:(p)=>{
        return `c7 45 cc ${p} c7 45`
    },
    func_entry:"55 89 e5 53 57 56",
    sub_offset:0x23c,
    onEnter: function (args) {
        try{
            const message = args[2]
            const size = message.add(Process.pointerSize).readUInt();
            const p =  message.add(0x8).readPointer()
            const msg_org = p.readUtf16String(size)
            const type = msg_org.substring(0,6)
            if(is_dev && !type.startsWith("[SY]02")){
                console.log(msg_org)
            }
            if(p && p.readUtf16String(4) === "[SY]"){
                const msg = msg_org.substring(6)
                if(type === "[SY]01"){
                    answer_result = {}
                    console.log("on_exam_data")
                    const e = JSON.parse(msg)
                    const id = e['id']
                    const spid = e['spid']
                    const subject = e['subject']
                    const program = e['program']

                    const path = `/exam/${spid}.json`
                    send({
                        action:"on_exam_data",
                        body:{
                            path,
                            id,spid,subject,program,
                            content:msg
                        }
                    })
                }
                if(type.startsWith("[SY]1")){
                    if(msg === "waiting-room-exam-end"){
                        return;
                    }
                    send({
                        action:"on_get_answer",
                        body:{
                            questionId:msg
                        }
                    })
                }

                if(type.startsWith("[SY]02") && render_frame_host_main){
                    execJsCode(formatTmpCode("window.setAnswers("+JSON.stringify(answer_result)+")"))
                    send({
                        action:"ping"
                    })
                }
            }
        }catch (e){
            console.log("console error",e.message)
        }
    }
}, 0 )

const ExecuteJavaScriptForTests = find_func_entry_by_string(
    "Render frame was disposed before WebFrameMain could be accessed",{
        patternCb:(p)=>{
            return `8d 4d e4 6a 3f 68 ${p} 53`
        },
        func_entry:"55 89 e5 53 57 56",
        addressOffset:(adr)=>{
            const a1 = adr.add(0x66)
            return a1.add(0x4).add(a1.readPointer());
        },
        nativeFunctionParams:{
            returnType:"pointer",
            argsType:["pointer","pointer","int","int","int","int","pointer"],
            callType:"thiscall"
        }
    }, 0 )


const jsExecTest = ExecuteJavaScriptForTests.nativeFunc

const ReloadFocusedFrame = find_func_entry_by_string("WebContentsImpl::ReloadFocusedFrame",{
    patternCb:(p)=>{
        return `8d 4d f0 c7 01 ${p} 8d 55`
    },
    func_entry:"55 89 e5 57 56",
    sub_offset:0x6f,
    nativeFunctionParams:{
        returnType:"void",
        argsType:["pointer"],
        callType:"thiscall"
    }
}, 0 )


const NotifyWebContentsFocused = find_func_entry_by_string("WebContentsImpl::NotifyWebContentsFocused",{
    patternCb:(p)=>{
        return `4d e8 c7 01 ${p} 8d`
    },
    sub_offset:0x8b,
    onEnter:function (args) {
        const {ecx} = this.context
        //console.log("Focused",JSON.stringify({render_frame_host_main,open_dev_tools_ecx}))
        if(!render_frame_host_main){
            ReloadFocusedFrame.nativeFunc(ecx)
        }
    }
}, 0 )

const WebContents_DOMContentLoaded = find_func_entry_by_string("dom-ready\0did",{
    patternCb:(p)=>{
        return `89 f1 6a 09 68 ${p} e8`
    },
    sub_scan_offset:0x100,
    sub_offset:0x37,
    onEnter: function (args) {
        console.log(">>>>>> WebContents DOMContentLoaded ecx",JSON.stringify({
            render_frame_host:args[0],render_frame_host_main
        }))
        if(!render_frame_host_main){
            render_frame_host_main = args[0]
            console.log("on_set_js_env")
            send({
                action:"on_set_js_env",
                body:{
                    render_frame_host_main,
                    execExecuteJavaScriptForTests_adr:ExecuteJavaScriptForTests.address
                }
            })
        }
        if(render_frame_host_main && render_frame_host_main.address === args[0].address){
            execJsCode(CODE_init)
        }
    }
},0)

let ack = null;
const PreHandleKeyboardEvent= find_func_entry_by_string("before-input-event",{
    patternCb:(p)=>{
        return `6a 12 68 ${p} e8`
    },
    sub_offset:0x95,
    sub_scan_offset:0x100,
    onEnter: async function (args) {
        const eventPtr = args[1];
        const type = eventPtr.add(0x28).readU32();
        const keyCode1 = eventPtr.add(0x50).readU16();
        const keyCode2 = eventPtr.add(0x54).readU16();

        if(type === 7 && keyCode1 === 114  && keyCode2 === 1){// F3
            console.log("!! render_frame_host_main",render_frame_host_main)
            console.log("answer_result",JSON.stringify(answer_result))
            console.log("is_dev",is_dev)
            execJsCode("console.log('test console log')")
            if(is_dev){
                execJsCode("alert('test ok!')")
                execJsCode(CODE_init)
            }
        }
      
    }
}, 0 )


function execJsCode(jsCode){
    if(!render_frame_host_main) return
    const dataPtr = Memory.alloc(jsCode.length * 2);
    const jsU16String = Memory.alloc(12);
    getJsU16string(jsCode,dataPtr,jsU16String)
    jsExecTest(ptr(render_frame_host_main),jsU16String,0,1,1,1,ptr(0))
}


if(recv_answer_adr){
    Interceptor.attach(ptr(recv_answer_adr), {
        onEnter: (args) => {
            try {
                const size = args[1].toInt32();
                const message = args[0].readUtf8String(size);
                console.log("answer",message);
                handleAnswer(message)
                console.log("answer_result",JSON.stringify(answer_result))
            }catch (e) {
                console.error(e)
            }
        }
    });
}

console.log("[+] init: is_dev",is_dev)
console.log("[+] init: recv_answer_adr",recv_answer_adr)
console.log("[+] init: recv_msg_adr",recv_msg_adr)
console.log("[+] init: render_frame_host_main",render_frame_host_main)
console.log("[+] init: openDevTools",openDevTools_func_adr)
console.log("[+] init: CloseDevTools",CloseDevTools_func_adr)
console.log("[+] init: IsDevToolsOpened",IsDevToolsOpened_func_adr)
console.log("[+] init: PreHandleKeyboardEvent",PreHandleKeyboardEvent.address)
console.log("[+] init: WebContents_DOMContentLoaded",WebContents_DOMContentLoaded.address)
console.log("[+] init: ExecuteJavaScriptForTests",ExecuteJavaScriptForTests.address)
console.log("[+] init: NotifyWebContentsFocused",NotifyWebContentsFocused.address)
console.log("[+] init: ReloadFocusedFrame",ReloadFocusedFrame.address)
console.log("[+] init: DidAddMessageToConsole",DidAddMessageToConsole.address)

const handleAnswer = (message)=>{
    if(message && message.indexOf("EXEC_CODE:") === 0){
        exec_code = message.substring(10)
    }
    if(message && message.indexOf("####") > -1){
        const [answer,cid] = message.split("####")
        answer_result = {
            ...answer_result,
            [cid]:answer
        }
    }
}
rpc.exports = {
    on_ack: function(message) {
        console.log("[rpc.on_ack]",message);
        handleAnswer(message)
    }
};
