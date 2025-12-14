(()=>{
    if(window._debug){
        console.log("[SY]code init!! v2")
    }

    window.autoShowAnswer = localStorage.getItem("autoShowAnswer") === "1";
    window.currentQid = localStorage.getItem("currentQid") || undefined;
    window.answers = {};

    window._show_pointer = false;
    

    // window._add_transparent_cursor = () => {
    //       // 透明光标的URL
    //     const transparentCursor = "url('data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7'), auto";
    //     html.style.cursor = transparentCursor;
    //     body.style.cursor = transparentCursor;
    // }

    // window._remove_transparent_cursor = () => {
    //     html.style.cursor = "";
    //     body.style.cursor = "";
    // }
    window._on_movemove = (e) => { 
        if(window._show_pointer){
            const {pageY,pageX} = e
            cursor_pointer.style.top = pageY+"px";
            cursor_pointer.style.left = pageX+"px";
        }
    };  

    window._on_moveenter = (e) => { 
        if(autoShowAnswer){
            window._show_pointer = true;
            // window._add_transparent_cursor()
            const {pageY,pageX} = e
            cursor_pointer.style.top = pageY+"px";
            cursor_pointer.style.left = pageX+"px";
            cursor_pointer.style.display = 'block';
        }       
    };  

    window._on_moveout = () => { 
        // window._remove_transparent_cursor()
        window._show_pointer = false;
        cursor_pointer.style.display = 'none';
        cursor_pointer.style.left = "-100px"
        cursor_pointer.style.top = "-100px"
    };  


    let style_01 = document.getElementById("style_01")
    if(style_01){
        style_01.remove()
    }
    if(!style_01){
        style_01 = document.createElement('style')
        style_01.id = "style_01"
        document.body.appendChild(style_01)
    }
    style_01.innerHTML = '.__sel_node{cursor:none !important}'
    //console.log(style_01.outerHTML)

    let debug_pannel = document.getElementById("debug_pannel")

    if(!debug_pannel && window._debug){ 
        debug_pannel = document.createElement("pre");
        debug_pannel.id = "debug_pannel";
        debug_pannel.style.position = "fixed"
        debug_pannel.style.zIndex = "100000"
        debug_pannel.style.left = "24px"
        debug_pannel.style.top = "48px"
        debug_pannel.style.display = "none"
        debug_pannel.style.backgroundColor = "red"
        debug_pannel.style.color = "white"
        debug_pannel.style.borderRadius = "12px"
        debug_pannel.style.padding = "12px"
        
        debug_pannel.style.opacity = "0.8"
        debug_pannel.style.overflow = "auto"
        debug_pannel.style.width = "360px"
        debug_pannel.style.height = "360px"
        document.body.append(debug_pannel)
    }

    let cursor_pointer = document.getElementById("cur_pointer")
    if(!cursor_pointer){ 
        cursor_pointer = document.createElement("img");
        cursor_pointer.id = "cur_pointer";
        cursor_pointer.style.position = "fixed"
        cursor_pointer.style.zIndex = "100000"
        cursor_pointer.style.pointerEvents = "none"
        cursor_pointer.style.left = "-100px"
        cursor_pointer.style.top = "-100px"
        cursor_pointer.style.display = "none"
        cursor_pointer.style.width = "auto"
        cursor_pointer.style.height = "24px"
        cursor_pointer.style.cursor = "none"
        cursor_pointer.style.transform = "translate(-2px, -2px)"
        cursor_pointer.src = "data:image/png;base64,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"
        document.body.append(cursor_pointer)
    }
        
    function getIndexFromChar(c){
        return c.charAt(0).toUpperCase().charCodeAt(0) - 'A'.charCodeAt(0);
    }
    function log_debug(...args){
        if(window._debug){
            console.log("[DEG]",...args)
        }
    }
    
    
    window.hasSelectClass = ()=>{
        const items = document.querySelectorAll(".__sel_node")
        return items.length > 0;
    }
    window.isMc = ()=>{
        const items = document.querySelectorAll(".mc-answer-container")
        return items.length > 0;
    }
    
    window.hasQuestionInputItem = (id)=>{
        if(!id){
            return false;
        }
        const item = document.querySelector(".question-stem-"+id)
        return item ? item : false;
    }
    window.handlePointer = ()=>{
        const items = document.querySelectorAll(".mc-answer-container")
        if(items.length === 0){
            log_debug("mc options is null")
            return;
        }

        if(!autoShowAnswer){
            log_debug("autoShowAnswer is false")
            return;
        }
        if(!currentQid){
            log_debug("currentQid is null")
            return;
        }
        if(!answers[currentQid]){
            log_debug("no answers")
            return;
        }
        
        if(answers[currentQid].length !== 1){
            log_debug("no answers")
            return;
        }
        const a = answers[currentQid]
        const index = getIndexFromChar(a)
        if (items[index].className.indexOf("__sel_node") === -1) {
            items[index].className = items[index].className + " __sel_node";
            log_debug("add __sel_node",index)
        }
        const __select = document.querySelector(".__sel_node");
        if(__select){
            const on_movemove = (e) => {
                window._on_movemove(e)
            };
            const on_moveout = (e)=>{        
                window._on_moveout()
            }
            
            const on_mouseenter = (e)=>{
                window._on_moveenter(e)
            }
            __select.addEventListener("mousemove", on_movemove); 
            __select.addEventListener("mouseleave", on_moveout);
            __select.addEventListener("mouseenter", on_mouseenter);
            log_debug("bind evetn!",index)
        }
    }
    window.removePointer = ()=>{
        const __select = document.querySelector(".__sel_node");
        if(__select){
            log_debug("[removePointer]",__select.className)
            __select.className = __select.className.replace(" __sel_node","")
            log_debug("[removePointer]",__select.className)
        }else{
            log_debug("[removePointer] no select node")
        }
    }

    window.createAnswerDiv = ()=>{
        if(!document.querySelector("#answer")){
            const answerSpan = document.createElement("div");
            answerSpan.id = "answer";
            answerSpan.style.position = "fixed"
            answerSpan.style.zIndex = "100000"
            answerSpan.style.right = "18px"
            answerSpan.style.color = "#bdbcbc"
            answerSpan.style.fontSize = "12px"
            answerSpan.style.bottom = "64px"
            document.body.append(answerSpan)
        }
    }
    window.handleJsonParse = (text,o)=>{
        if(o && o.id && o.spid && o.program && o.subject){
            window.answers = {}
            console.log("[SY]01"+text)
        }
    }
    if(!window.orgJsonParse){
        window.orgJsonParse = JSON.parse;
        JSON.parse = function(text) {
            const o = window.orgJsonParse.apply(this, arguments);
            handleJsonParse(text,o)
            return o;
        };
    }

    window.onChangeCid = (questionId)=>{
        window.currentQid = questionId
        localStorage.setItem("currentQid",questionId)
        console.log("[SY]10"+questionId)
    }
    window.handleJsonStringify = (o)=>{
        if(o && o.questionId && o.counter !== undefined){
            if(window.currentQid !== o.questionId){
                window.onChangeCid(o.questionId)
            }
        }else if(o && o.questionId && o.questionNumber !== undefined && o.sectionName !== undefined){
            if(window.currentQid !== o.questionId){
                window.onChangeCid(o.questionId)
            }
        }else if(o && o.targetQuestionId && !o.targetQuestionNumber.startsWith("answer")&& !o.targetQuestionNumber.startsWith("section")){
            if(window.currentQid !== o.targetQuestionId){
                window.onChangeCid(o.targetQuestionId)
            }
        }
    }
    if(!window.orgJsonStringify){
        window.orgJsonStringify = JSON.stringify;
        JSON.stringify = function(o) {
            const r = window.orgJsonStringify.apply(this, arguments);
            window.handleJsonStringify(o)
            return r;
        };
    }

    window.hasQestionNumber = ()=>{
        const sn = document.querySelector(".question-number-display>div")
        return !!sn;
    }

    window.handleKey = ()=>{
        window.autoShowAnswer = !window.autoShowAnswer
        localStorage.setItem("autoShowAnswer",window.autoShowAnswer ? "1":"0");
        if(window.currentQid && (!window.answers[window.currentQid] || window.autoShowAnswer)){
            console.log("[SY]11"+window.currentQid)
        }
    }
    if(!window.keydownBinded){
        window.keydownBinded = true;
        document.addEventListener('keydown', (event) => {
            if (event.ctrlKey) {
                window.handleKey()
            }
        });
    }

    if(!window.loopGetAnswer){
        window.loopGetAnswer = true;
        setInterval(()=>{
            if(!window.hasQestionNumber()){
                window.currentQid = undefined;
            }else{
                console.log("[SY]02")
            }
        },500)
    }
    window.loopGap = 800 
    window.loopGetAnswer1 = false;

    window.loopFunction = ()=>{
        const isMcOption = window.isMc();

        const questionInput = window.hasQuestionInputItem(currentQid)

        const hasQestionNumber = window.hasQestionNumber()
        const hasSelectClassName = window.hasSelectClass();
        const currentAs = answers[currentQid] !==undefined ?  answers[currentQid] : ""
        const currentMcIndex = Boolean(currentAs.length === 1 && isMcOption) ? getIndexFromChar(currentAs) : -1
       
        if(debug_pannel){
             debug_pannel.innerHTML = JSON.stringify({
                hasSelectClassName,
                currentMcIndex,
                currentAs,
                currentQid,
                autoShowAnswer,
                isMcOption,
                questionInput:!!questionInput,
                answers
            },null,2)
            if(!hasQestionNumber){
                debug_pannel.style.display = "none";
            }else{
                debug_pannel.style.display = !window._debug ? "none":"block";
            }
        }
            
        if(!autoShowAnswer){
            window.removeAnswer();
            return;
        }
        if(!isMcOption && questionInput){
            if(currentAs.length > 0){
                let item = document.querySelector("#__input_item_res")
                if(!item){
                    item = document.createElement("span")
                    item.id="__input_item_res"
                    item.style.display = 'inline'
                    item.style.paddingLeft = '8px'
                    const {lastElementChild} = questionInput
                    if(lastElementChild){
                        lastElementChild.appendChild(item)
                    }else{
                        questionInput.appendChild(item)
                    }
                }
                item.innerHTML = currentAs
            }
            
        }
         if(isMcOption && currentMcIndex > -1){
            if(!hasSelectClassName){
                window.handlePointer();
            }
        }
    }
    window.removeAnswer = ()=>{
        const hasSelectClassName = window.hasSelectClass();
        if(hasSelectClassName){
            window._on_moveout();
            window.removePointer()
        }
        let item = document.querySelector("#__input_item_res")
        if(item){
            item.remove();
        }
    }

    if(!window.loopGetAnswer1){
        window.loopGetAnswer1 = true;
        setInterval(()=>{
            window.loopFunction()
        },window.loopGap)
    }
    
    window.setAnswers = (answers)=>{
        window.answers = answers;
    }
})()


